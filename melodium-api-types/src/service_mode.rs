//! How a cluster is run, and for whom.

use serde::{Deserialize, Serialize};

/// How a cluster is run, and for whom.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ServiceMode {
    /// Run by the platform, shared between organizations.
    Shared,
    /// Run by the platform for one organization.
    Dedicated,
    /// Run by the organization itself.
    SelfManaged,
    /// A mode this version of the types does not know.
    #[serde(other)]
    Unknown,
}
