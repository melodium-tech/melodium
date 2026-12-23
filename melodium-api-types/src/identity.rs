//! Identity tokens of runs, which clouds and stores trust through federation.

use crate::DateTime;
use serde::{Deserialize, Serialize};

/// What a run asks an identity token for (`run_id_token`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct IdTokenRequest {
    /// The audience the identity token is made for.
    pub audience: String,
}

/// An identity token of a run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct IdTokenResponse {
    /// The signed identity token.
    pub value: String,
    /// When it stops being valid.
    pub expires_at: DateTime,
}
