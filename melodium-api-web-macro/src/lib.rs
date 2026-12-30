//! Exports the `pub async fn (&self, ..) -> ApiResult<T>` of an `impl` block of the HTTP clients of
//! the API of Cadence.CI to JavaScript.
//!
//! `#[web_api(export = "Api")]` keeps the `impl` block as it is. Behind `cfg(feature = "web")`, it
//! also defines a hidden `#[macro_export]` macro, named from the crate, the export and the module
//! (the file stem), that takes `($target:ty, $js_class:literal)` and expands to a
//! `#[wasm_bindgen(js_class = ..)] impl $target` with one wrapper per method. The wrappers forward
//! to `self.inner.<method>(..)`, so that the class may hold a client that dereferences to the one
//! the methods belong to. Each wrapper carries the doc comments of its method, which `wasm-bindgen`
//! writes in the `.d.ts`.
//!
//! The macro needs the crate using it to have, at its root, `__web_runtime`, the `web` module of
//! `melodium-api-client`, and `types`, the types of the client.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{
    parse::Parser, parse_macro_input, Expr, ExprLit, FnArg, GenericArgument, ImplItem, ItemImpl,
    Lit, Meta, Pat, PathArguments, ReturnType, Type,
};

fn last_segment(ty: &Type) -> Option<(&syn::Ident, &PathArguments)> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|s| (&s.ident, &s.arguments)),
        _ => None,
    }
}

fn single_generic(arguments: &PathArguments) -> Option<&Type> {
    match arguments {
        PathArguments::AngleBracketed(args) if args.args.len() == 1 => match args.args.first() {
            Some(GenericArgument::Type(ty)) => Some(ty),
            _ => None,
        },
        _ => None,
    }
}

/// Whether the type is the plain name, like `Uuid`, without arguments.
fn is_plain(ty: &Type, name: &str) -> bool {
    last_segment(ty).is_some_and(|(ident, args)| ident == name && args.is_none())
}

/// The inner type of `Name<Inner>`.
fn generic_of<'a>(ty: &'a Type, name: &str) -> Option<&'a Type> {
    let (ident, args) = last_segment(ty)?;
    if ident == name {
        single_generic(args)
    } else {
        None
    }
}

fn is_numeric(name: &str) -> bool {
    matches!(
        name,
        "u8" | "u16" | "u32" | "i8" | "i16" | "i32" | "f32" | "f64" | "usize" | "isize"
    )
}

/// What a parameter becomes in JavaScript, and how to give it to the client.
struct Param {
    declared: TokenStream2,
    conversion: TokenStream2,
    call: TokenStream2,
}

fn parse_uuid(value: &syn::Ident) -> TokenStream2 {
    quote!($crate::__web_runtime::parse_uuid(&#value)?)
}

fn map_param(name: &syn::Ident, ty: &Type) -> Result<Param, String> {
    let owned = format_ident!("{}_owned", name);
    let plain = |declared: TokenStream2, call: TokenStream2| Param {
        declared,
        conversion: quote!(),
        call,
    };
    if let Type::Reference(reference) = ty {
        if reference.mutability.is_some() {
            return Err(format!("parameter `{name}` is a mutable reference"));
        }
        let inner = &*reference.elem;
        if is_plain(inner, "str") || is_plain(inner, "String") {
            return Ok(plain(quote!(#name: String), quote!(&#name)));
        }
        if is_plain(inner, "Uuid") {
            let parse = parse_uuid(name);
            return Ok(Param {
                declared: quote!(#name: String),
                conversion: quote!(let #owned = #parse;),
                call: quote!(&#owned),
            });
        }
        if matches!(inner, Type::Slice(_) | Type::Reference(_) | Type::Tuple(_))
            || generic_of(inner, "Vec").is_some()
        {
            return Err(format!("parameter `{name}` has an unsupported reference type"));
        }
        return Ok(plain(quote!(#name: #inner), quote!(&#name)));
    }
    if is_plain(ty, "Uuid") {
        let parse = parse_uuid(name);
        return Ok(Param {
            declared: quote!(#name: String),
            conversion: quote!(let #owned = #parse;),
            call: quote!(#owned),
        });
    }
    if let Some(inner) = generic_of(ty, "Option") {
        if let Type::Reference(reference) = inner {
            let inner = &*reference.elem;
            if is_plain(inner, "str") || is_plain(inner, "String") {
                return Ok(plain(quote!(#name: Option<String>), quote!(#name.as_deref())));
            }
            if is_plain(inner, "Uuid") {
                let parse = parse_uuid(&format_ident!("value"));
                return Ok(Param {
                    declared: quote!(#name: Option<String>),
                    conversion: quote!(
                        let #owned = match &#name {
                            Some(value) => Some(#parse),
                            None => None,
                        };
                    ),
                    call: quote!(#owned.as_ref()),
                });
            }
            return Ok(plain(quote!(#name: Option<#inner>), quote!(#name.as_ref())));
        }
        if is_plain(inner, "Uuid") {
            let parse = parse_uuid(&format_ident!("value"));
            return Ok(Param {
                declared: quote!(#name: Option<String>),
                conversion: quote!(
                    let #owned = match &#name {
                        Some(value) => Some(#parse),
                        None => None,
                    };
                ),
                call: quote!(#owned),
            });
        }
    }
    if let Some(inner) = generic_of(ty, "Vec") {
        if !(is_plain(inner, "u8") || is_plain(inner, "String")) {
            return Err(format!("parameter `{name}` is a Vec of an unsupported type"));
        }
    }
    Ok(plain(quote!(#name: #ty), quote!(#name)))
}

/// The TypeScript name of an item of a list.
fn ts_item(ty: &Type) -> Result<String, String> {
    let Some((ident, args)) = last_segment(ty) else {
        return Err("the items of a list are not a plain type".into());
    };
    if !args.is_none() {
        return Err("the items of a list have generic arguments".into());
    }
    let name = ident.to_string();
    Ok(match name.as_str() {
        "String" | "Uuid" => "string".into(),
        "bool" => "boolean".into(),
        "u64" | "i64" => "bigint".into(),
        n if is_numeric(n) => "number".into(),
        _ => name,
    })
}

/// Declared return type, attributes, and conversion of the Ok value.
struct Return {
    declared: TokenStream2,
    attributes: TokenStream2,
    converter: TokenStream2,
}

fn map_return(ty: &Type) -> Result<Return, String> {
    let ok = generic_of(ty, "ApiResult").ok_or("the return type is not `ApiResult<T>`")?;
    let direct = |declared: TokenStream2| Return {
        declared,
        attributes: quote!(),
        converter: quote!(|value| value),
    };
    if is_plain(ok, "Uuid") {
        return Ok(Return {
            declared: quote!(String),
            attributes: quote!(),
            converter: quote!(|value| value.to_string()),
        });
    }
    if let Some(inner) = generic_of(ok, "Option") {
        if is_plain(inner, "Uuid") {
            return Ok(Return {
                declared: quote!(Option<String>),
                attributes: quote!(),
                converter: quote!(|value| value.map(|id| id.to_string())),
            });
        }
        if generic_of(inner, "Vec").is_some() || generic_of(inner, "Option").is_some() {
            return Err("an `Option` of a list or of an `Option` is not supported".into());
        }
        return Ok(direct(quote!(#ok)));
    }
    if let Some(item) = generic_of(ok, "Vec") {
        if is_plain(item, "u8") {
            return Ok(direct(quote!(#ok)));
        }
        let ts = format!("{}[]", ts_item(item)?);
        let element = if is_plain(item, "Uuid") {
            quote!(item.to_string())
        } else {
            quote!(item)
        };
        return Ok(Return {
            declared: quote!($crate::__web_runtime::wasm_bindgen::JsValue),
            attributes: quote!(#[wasm_bindgen(unchecked_return_type = #ts)]),
            converter: quote!(|list| {
                let array = $crate::__web_runtime::js_sys::Array::new();
                for item in list {
                    array.push(&$crate::__web_runtime::wasm_bindgen::JsValue::from(#element));
                }
                $crate::__web_runtime::wasm_bindgen::JsValue::from(array)
            }),
        });
    }
    Ok(direct(quote!(#ok)))
}

/// The name given to `export = "<name>"`.
fn parse_export(attr: TokenStream) -> syn::Result<String> {
    let metas = syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated
        .parse(attr)?;
    for meta in &metas {
        if let Meta::NameValue(pair) = meta {
            if pair.path.is_ident("export") {
                if let Expr::Lit(ExprLit {
                    lit: Lit::Str(name),
                    ..
                }) = &pair.value
                {
                    let value = name.value();
                    if !value.is_empty()
                        && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    {
                        return Ok(value);
                    }
                    return Err(syn::Error::new_spanned(
                        name,
                        "the export name must be letters, digits and underscores",
                    ));
                }
            }
        }
    }
    Err(syn::Error::new(
        proc_macro2::Span::call_site(),
        "expected `#[web_api(export = \"<name>\")]`",
    ))
}

/// The wrapper of a method, or what makes it not exportable.
fn wrapper(function: &syn::ImplItemFn) -> Result<TokenStream2, String> {
    let name = &function.sig.ident;
    match function.sig.inputs.first() {
        Some(FnArg::Receiver(r)) if r.reference.is_some() && r.mutability.is_none() => {}
        Some(FnArg::Receiver(_)) => return Err("it does not take `&self`".into()),
        _ => return Err("it takes no `self`".into()),
    }
    let ReturnType::Type(_, return_type) = &function.sig.output else {
        return Err("it has no return type".into());
    };
    let mapped = map_return(return_type)?;
    if !function.sig.generics.params.is_empty() {
        return Err("it is generic".into());
    }
    let mut declared = Vec::new();
    let mut conversions = Vec::new();
    let mut calls = Vec::new();
    for argument in function.sig.inputs.iter().skip(1) {
        let FnArg::Typed(typed) = argument else {
            return Err("it has an unexpected receiver".into());
        };
        let Pat::Ident(pattern) = &*typed.pat else {
            return Err("it has a parameter that is not a plain name".into());
        };
        let param = map_param(&pattern.ident, &typed.ty)?;
        declared.push(param.declared);
        conversions.push(param.conversion);
        calls.push(param.call);
    }
    let Return {
        declared: declared_return,
        attributes,
        converter,
    } = mapped;
    // The doc comments of the method, for the `.d.ts` and whatever reads the wrappers.
    let docs = function
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("doc"));
    Ok(quote! {
        #(#docs)*
        #attributes
        pub async fn #name(&self, #(#declared),*)
            -> ::core::result::Result<#declared_return, $crate::__web_runtime::ApiError>
        {
            #(#conversions)*
            self.inner
                .#name(#(#calls),*)
                .await
                .map(#converter)
                .map_err($crate::__web_runtime::ApiError::from)
        }
    })
}

/// Exports the public `async` methods of an `impl` block to JavaScript. They must take `&self`:
/// a public `async` method that does not is a compile error with the `web` feature.
///
/// `set_token` and `unset_token` are not exported, the class defines them itself.
#[proc_macro_attribute]
pub fn web_api(attr: TokenStream, item: TokenStream) -> TokenStream {
    let export = match parse_export(attr) {
        Ok(export) => export,
        Err(err) => return err.to_compile_error().into(),
    };
    let input = parse_macro_input!(item as ItemImpl);

    let Some(module) = proc_macro::Span::call_site()
        .local_file()
        .and_then(|path| path.file_stem().map(|s| s.to_string_lossy().into_owned()))
    else {
        return syn::Error::new_spanned(
            &input.self_ty,
            "the file of the `impl` block cannot be known to name the exported macro",
        )
        .to_compile_error()
        .into();
    };
    let package = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    let identifier = |text: &str| -> String {
        text.chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect()
    };
    let macro_name = format_ident!(
        "__web_api_{}_{}_{}",
        identifier(&package),
        identifier(&export),
        identifier(&module)
    );

    let mut wrappers = Vec::new();
    let mut errors = Vec::new();
    for item in &input.items {
        let ImplItem::Fn(function) = item else {
            continue;
        };
        let exported = matches!(function.vis, syn::Visibility::Public(_))
            && function.sig.asyncness.is_some();
        let name = &function.sig.ident;
        if !exported || name == "set_token" || name == "unset_token" {
            continue;
        }
        match wrapper(function) {
            Ok(wrapper) => wrappers.push(wrapper),
            Err(reason) => {
                let message = format!("web_api: `{name}` cannot be exported to JavaScript: {reason}");
                errors.push(
                    syn::Error::new_spanned(&function.sig, message).to_compile_error(),
                );
            }
        }
    }

    // Errors only come with the feature, native builds do not export anything.
    let errors = if errors.is_empty() {
        quote!()
    } else {
        quote! {
            #[cfg(feature = "web")]
            const _: () = { #(#errors)* };
        }
    };

    quote! {
        #input

        #errors

        #[cfg(feature = "web")]
        #[doc(hidden)]
        #[macro_export]
        macro_rules! #macro_name {
            ($target:ty, $js_class:literal) => {
                const _: () = {
                    #[allow(unused_imports)]
                    use $crate::types::*;
                    #[::wasm_bindgen::prelude::wasm_bindgen(js_class = $js_class)]
                    impl $target {
                        #(#wrappers)*
                    }
                };
            };
        }
    }
    .into()
}
