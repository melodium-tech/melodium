use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Cache {
    pub id: Uuid,
    pub name: String,
    /// Its cache scope, none for the organization's default one.
    pub scope_id: Option<Uuid>,
    /// The version restores get: the one completed last.
    pub version: Option<Uuid>,
    /// Versions kept, the current one, older ones not deleted yet and those being uploaded.
    pub versions: u64,
    /// Of the current version, as `sha256`, `writer_run_id` and `last_access_date`.
    pub size: u64,
    pub sha256: Option<String>,
    /// Written by a public run: only public runs read it.
    pub public: bool,
    /// False until a first version is completed.
    pub complete: bool,
    pub writer_run_id: Option<Uuid>,
    pub created_date: DateTime,
    pub last_access_date: DateTime,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheList {
    /// Most recently used first.
    pub caches: Vec<Cache>,
    /// Bytes the organization keeps on the storage managed by Cadence.CI, caches and artifacts.
    pub managed_usage: u64,
    /// What its plans allow there.
    pub managed_quota: u64,
}

/// A restore a run asked for, hit or miss.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheRestore {
    /// The name asked for.
    pub requested_name: Option<String>,
    /// The keys asked for, by restores from before caches had names.
    pub requested_keys: Vec<String>,
    /// The name, or the key, of the cache restored.
    pub matched_key: Option<String>,
    /// The version restored.
    pub version: Option<Uuid>,
    /// The cache scope the restored cache came from, none for the organization's default one.
    pub scope_id: Option<Uuid>,
    pub sha256: Option<String>,
    pub restore_date: DateTime,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheRestoreList {
    /// In the order the run asked.
    pub restores: Vec<CacheRestore>,
}
