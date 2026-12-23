//! Versions of secrets, as runs write them.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// A version of a secret, without its value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretVersionInfo {
    /// Its number, from 1.
    pub version: u32,
    /// When it was written.
    pub created_date: DateTime,
    /// The member who wrote it, absent when a run did.
    pub created_by_user_id: Option<Uuid>,
    /// The run that wrote it, absent when a member did.
    pub created_by_run_id: Option<Uuid>,
}
