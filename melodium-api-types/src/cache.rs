use crate::{StorageRequest, Uuid};
use serde::{Deserialize, Serialize};

/// The cache to restore, by name. Fallbacks to other names are the program's own.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheRestoreRequest {
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum CacheRestoreResponse {
    /// The current version's archive to download, to check against `sha256` before using it.
    Hit {
        name: String,
        version: Uuid,
        size: u64,
        sha256: String,
        download: StorageRequest,
    },
    /// No cache of that name, or none completed yet: normal, never an error.
    Miss,
}
