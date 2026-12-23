//! Where the account of a user stands.

use serde::{Deserialize, Serialize};

/// Where the account of a user stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum UserState {
    /// Registered, waiting for the confirmation of its address.
    ConfirmationPending,
    /// In use.
    Active,
    /// Suspended.
    Suspended,
    /// Removed.
    Removed,
    /// A state this version of the types does not know.
    #[serde(other)]
    Unknown,
}
