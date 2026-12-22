//! What the JavaScript face of the clients is made of, with the `web` feature.
//!
//! A crate defining the JavaScript class of an API defines it with
//! [`web_class!`](crate::web_class!) around the client it owns, then gets the methods of every
//! layer below with the `web_exports!` of the client crate. The crate defining the class needs
//! `wasm-bindgen` as a direct dependency, as the code that `#[wasm_bindgen]` generates names it.
//! The rest of what the macros generate reaches `js-sys` and the clients through this module.

use crate::types::Uuid;
use wasm_bindgen::prelude::*;

pub use js_sys;
pub use wasm_bindgen;
pub use wasm_bindgen_futures;

/// What kind of failure a call had.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[wasm_bindgen]
pub enum ApiErrorKind {
    NotAuthenticated,
    SystemError,
}

/// The error of a call, as JavaScript sees it.
#[derive(Debug, Clone)]
#[wasm_bindgen]
pub struct ApiError {
    pub kind: ApiErrorKind,
    #[wasm_bindgen(skip)]
    pub message: Option<String>,
    /// HTTP status of the API's answer, when it answered with an error status.
    #[wasm_bindgen(skip)]
    pub status: Option<u16>,
    /// What the API answered along with an error status, which says why a request was refused.
    #[wasm_bindgen(skip)]
    pub body: Option<String>,
}

#[wasm_bindgen]
impl ApiError {
    #[wasm_bindgen(getter)]
    pub fn message(&self) -> Option<String> {
        self.message.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn status(&self) -> Option<u16> {
        self.status
    }

    #[wasm_bindgen(getter)]
    pub fn body(&self) -> Option<String> {
        self.body.clone()
    }
}

impl From<crate::ApiError> for ApiError {
    fn from(value: crate::ApiError) -> Self {
        match value {
            crate::ApiError::NotAuthenticated => ApiError {
                kind: ApiErrorKind::NotAuthenticated,
                message: None,
                status: None,
                body: None,
            },
            crate::ApiError::HttpError { status, body } => ApiError {
                kind: ApiErrorKind::SystemError,
                message: Some(format!("HttpError({status:?})")),
                status: Some(status.as_u16()),
                body,
            },
            err => ApiError {
                kind: ApiErrorKind::SystemError,
                message: Some(format!("{err:?}")),
                status: None,
                body: None,
            },
        }
    }
}

/// A `Uuid` given as a string by JavaScript. A string that is not one is a `SystemError`.
pub fn parse_uuid(value: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(value).map_err(|err| ApiError {
        kind: ApiErrorKind::SystemError,
        message: Some(err.to_string()),
        status: None,
        body: None,
    })
}

/// Defines the JavaScript class of an API around the client it owns.
///
/// `web_class!(WebApi, "Api", crate::Api, |url| crate::Api::new(HttpClient::new(), url))` defines
/// `WebApi`, exported as `Api`, holding the client in its `inner` field, with `new(url)`,
/// `set_token(token)` and `unset_token()`. The methods of the client come with the `web_exports!`
/// of its crate, invoked with the same class.
#[macro_export]
macro_rules! web_class {
    ($name:ident, $js_name:literal, $inner:ty, $new:expr) => {
        #[::wasm_bindgen::prelude::wasm_bindgen(js_name = $js_name)]
        pub struct $name {
            pub(crate) inner: $inner,
        }

        #[::wasm_bindgen::prelude::wasm_bindgen(js_class = $js_name)]
        impl $name {
            #[wasm_bindgen(constructor)]
            pub fn new(url: &str) -> $name {
                let build: fn(&str) -> $inner = $new;
                $name { inner: build(url) }
            }

            pub async fn set_token(&self, token: String) -> Result<(), $crate::web::ApiError> {
                self.inner
                    .set_token(&token)
                    .await
                    .map_err($crate::web::ApiError::from)
            }

            pub async fn unset_token(&self) -> Result<(), $crate::web::ApiError> {
                self.inner
                    .unset_token()
                    .await
                    .map_err($crate::web::ApiError::from)
            }
        }
    };
}
