#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod accounts;
mod billing;
mod compute;
mod runs;
mod storage;
mod supply;

use core::ops::Deref;

pub use melodium_api_client::{ApiError, ApiResult, HttpClient};
pub use melodium_service_api_types as types;

/// The client of the services around Mélodium, on the API of Cadence.CI. It makes the calls of
/// [`melodium_api_client::Api`], which it dereferences to.
#[derive(Debug)]
pub struct Api {
    base: melodium_api_client::Api,
}

impl Deref for Api {
    type Target = melodium_api_client::Api;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl Api {
    /// Makes a client of the API at `base_url`, without a token.
    ///
    /// The address of the API is `https://api.melodium.tech/0.1`. Calls that need a token fail with
    /// [`ApiError::NotAuthenticated`] until
    /// [`Api::set_token`](melodium_api_client::Api::set_token) gives one.
    pub fn new(http_client: HttpClient, base_url: &str) -> Self {
        Self {
            base: melodium_api_client::Api::new(http_client, base_url),
        }
    }
}

/// With the `web` feature, the runtime the code of `#[web_api]` refers to.
#[cfg(feature = "web")]
#[doc(hidden)]
pub use melodium_api_client::web as __web_runtime;

/// Exports to JavaScript the methods of [`Api`], and the ones of [`melodium_api_client::Api`] it
/// dereferences to, on the class `$target`, exported as `$js_class`.
///
/// The class holds an `inner` field that is, or dereferences to, an [`Api`]. Every module that has
/// `#[web_api]` is invoked here, `tests/web_exports.rs` fails when one is missing.
#[cfg(feature = "web")]
#[macro_export]
macro_rules! web_exports {
    ($target:ty, $js_class:literal) => {
        $crate::__web_api_melodium_service_api_client_Api_accounts!($target, $js_class);
        $crate::__web_api_melodium_service_api_client_Api_billing!($target, $js_class);
        $crate::__web_api_melodium_service_api_client_Api_compute!($target, $js_class);
        $crate::__web_api_melodium_service_api_client_Api_runs!($target, $js_class);
        $crate::__web_api_melodium_service_api_client_Api_storage!($target, $js_class);
        $crate::__web_api_melodium_service_api_client_Api_supply!($target, $js_class);
        $crate::__api_client::web_exports!($target, $js_class);
    };
}

#[cfg(feature = "web")]
#[doc(hidden)]
pub use melodium_api_client as __api_client;
