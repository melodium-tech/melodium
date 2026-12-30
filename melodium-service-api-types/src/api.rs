//! The version of the API.

use crate::DateTime;
use serde::{Deserialize, Serialize};

/// The version of the API, as `api_version` gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ApiVersion {
    /// Its version number.
    pub version: String,
    /// The commit it was built from.
    pub hash: String,
    /// When it was built.
    pub date: DateTime,
}
