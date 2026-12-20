#![doc = include_str!("../README.md")]

mod api;
pub mod core;
mod error;

pub use api::Api;
pub use error::{ApiError, ApiResult};
pub use melodium_api_types as types;
pub use reqwest::Client as HttpClient;
