//! The plain answer of calls that only say whether they did what they were asked.

use serde::{Deserialize, Serialize};

/// The answer of a call that only says whether it did what it was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ApiResponse {
    /// Whether it did. A refusal is an error status; `false` is a success status that did nothing,
    /// as each method says.
    pub success: bool,
}
