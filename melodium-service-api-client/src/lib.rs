#![doc = include_str!("../README.md")]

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
    pub fn new(http_client: HttpClient, base_url: &str) -> Self {
        Self {
            base: melodium_api_client::Api::new(http_client, base_url),
        }
    }
}
