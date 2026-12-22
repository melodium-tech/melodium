#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod api;
pub mod core;
mod error;
#[cfg(feature = "web")]
pub mod web;
#[cfg(all(test, feature = "web"))]
#[path = "shapes_test/shapes.rs"]
mod shapes;

pub use api::Api;
pub use error::{ApiError, ApiResult};
pub use melodium_api_types as types;
pub use reqwest::Client as HttpClient;

/// With the `web` feature, the runtime the code of `#[web_api]` refers to.
#[cfg(feature = "web")]
#[doc(hidden)]
pub use web as __web_runtime;

/// Exports to JavaScript the methods of [`Api`] on the class `$target`, exported as `$js_class`.
///
/// The class holds an `inner` field that is, or dereferences to, an [`Api`]. Every module that has
/// `#[web_api]` is invoked here, `tests/web_exports.rs` fails when one is missing.
#[cfg(feature = "web")]
#[macro_export]
macro_rules! web_exports {
    ($target:ty, $js_class:literal) => {
        $crate::__web_api_melodium_api_client_Api_api!($target, $js_class);
    };
}
