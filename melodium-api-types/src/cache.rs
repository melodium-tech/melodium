//! Restoring a cache for a run.

use crate::{StorageRequest, Uuid};
use serde::{Deserialize, Serialize};

/// The cache to restore, by name. Fallbacks to other names are the program's own.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheRestoreRequest {
    /// The name of the cache, up to 512 characters, without control characters.
    pub name: String,
}

/// What `run_cache_restore` answers: a version to download, or a miss.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum CacheRestoreResponse {
    /// The current version's archive to download, to check against `sha256` before using it.
    Hit {
        /// The name of the cache restored.
        name: String,
        /// The version restored.
        version: Uuid,
        /// Its size, in bytes.
        size: u64,
        /// Its SHA-256, to check the download against.
        sha256: String,
        /// The request that downloads it, presigned for a time.
        download: StorageRequest,
    },
    /// No cache of that name, or none completed yet: normal, never an error.
    Miss,
}
