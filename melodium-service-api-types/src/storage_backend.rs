use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum StorageBackendRole {
    /// Receives the organization's new caches and artifacts. One at most.
    Primary,
    /// Receives copies of its artifacts.
    Replica,
    /// Receives nothing new; what it holds stays readable.
    Unused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum StorageBackendStatus {
    Unchecked,
    Active,
    /// Its last check failed: nothing goes to it, nor to Cadence.CI storage instead.
    Failing,
}

/// What kind of storage a backend is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum StorageBackendKind {
    #[serde(rename = "s3")]
    S3,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackend {
    pub id: Uuid,
    /// None for the bucket managed by Cadence.CI.
    pub organization_id: Option<Uuid>,
    pub name: String,
    pub kind: StorageBackendKind,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub path_prefix: String,
    pub path_style: bool,
    pub manage_cors: bool,
    pub role: StorageBackendRole,
    pub status: StorageBackendStatus,
    pub last_check_date: Option<DateTime>,
    pub last_error: Option<String>,
    /// Whether the bucket locks what is kept there (Object Lock), so compliance records on it
    /// (evidence artifacts) can't be deleted before their time. None until checked.
    #[serde(default)]
    pub object_lock: Option<bool>,
    pub added_date: DateTime,
    pub removed_date: Option<DateTime>,
    /// Copies of artifacts still to make on it.
    #[serde(default)]
    pub pending_copies: u64,
    /// Copies that failed, tried again once a manual check passes.
    #[serde(default)]
    pub failed_copies: u64,
}

/// An S3 region the API knows (#177), with the endpoint and region a storage backend there
/// takes. Any other S3 service can still be given by hand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageRegion {
    /// The provider offering the storage, named as for compute (Cellar is `clever_cloud`).
    pub provider: super::Provider,
    /// As `NewStorageBackendRequest::region` takes it.
    pub region: String,
    /// Where it is as the provider names it, or the offer's name when where isn't known.
    pub name: String,
    /// As `NewStorageBackendRequest::endpoint` takes it.
    pub endpoint: String,
    /// ISO 3166-1 alpha-2, none when not known.
    pub country: Option<String>,
    /// Where it is, to the city at best, none when not known (as for compute zones).
    pub location: Option<super::ProviderLocation>,
    pub eu: Option<bool>,
    pub eea: Option<bool>,
}
