//! Storages of an organization's own, their checks and CORS rules.

use crate::{DateTime, HttpMethod, Uuid};
use serde::{Deserialize, Serialize};

/// What an organization's storage of its own receives.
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

/// How a storage of its own answered its last check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum StorageBackendStatus {
    /// Not checked yet.
    Unchecked,
    /// Its last check passed.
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
    /// S3-compatible storage.
    #[serde(rename = "s3")]
    S3,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// A bucket where an organization keeps its caches and artifacts, without its credentials.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackend {
    /// The id of the storage.
    pub id: Uuid,
    /// None for the bucket managed by Cadence.CI.
    pub organization_id: Option<Uuid>,
    /// Its name.
    pub name: String,
    /// What kind of storage it is.
    pub kind: StorageBackendKind,
    /// The address of the storage service.
    pub endpoint: String,
    /// The region of the bucket.
    pub region: String,
    /// The bucket.
    pub bucket: String,
    /// Prepended to every key, empty for none.
    pub path_prefix: String,
    /// Whether URLs put the bucket in the path rather than the host.
    pub path_style: bool,
    /// Whether the API sets its CORS rule on the bucket.
    pub manage_cors: bool,
    /// What it receives.
    pub role: StorageBackendRole,
    /// How it answered its last check.
    pub status: StorageBackendStatus,
    /// When it was last checked, absent until then.
    pub last_check_date: Option<DateTime>,
    /// What its last check failed on, absent when it passed.
    pub last_error: Option<String>,
    /// Whether the bucket locks what is kept there (Object Lock), so compliance records on it
    /// (evidence artifacts) can't be deleted before their time. None until checked.
    #[serde(default)]
    pub object_lock: Option<bool>,
    /// When it was registered.
    pub added_date: DateTime,
    /// When it was removed, absent while it is not.
    pub removed_date: Option<DateTime>,
    /// Copies of artifacts still to make on it.
    #[serde(default)]
    pub pending_copies: u64,
    /// Copies that failed, tried again once a manual check passes.
    #[serde(default)]
    pub failed_copies: u64,
}

/// An artifact of which a backend holds the only complete copy of a file: removing or forgetting
/// the backend loses it, and is refused while it is locked and not expired.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendOnlyCopy {
    /// The artifact.
    pub artifact_id: Uuid,
    /// Its run.
    pub run_id: Uuid,
    /// Its name.
    pub name: String,
    /// Whether it is locked.
    pub locked: bool,
    /// When it expires, absent when it never does.
    pub expire_date: Option<DateTime>,
}

/// A CORS rule of this environment, in the S3 JSON shape (`CORSRules` of the AWS CLI, in snake
/// case) so that it can be pasted in the console or the CLI of a bucket set up by hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendCorsRule {
    /// The id of the rule.
    pub id: String,
    /// The origins it allows.
    pub allowed_origins: Vec<String>,
    /// The methods it allows.
    pub allowed_methods: Vec<HttpMethod>,
    /// The headers it exposes to the browser.
    pub expose_headers: Vec<String>,
    /// How long browsers may cache it, in seconds.
    pub max_age_seconds: u32,
}

/// The CORS rules a bucket needs for browsers to read from it, exactly as `manage_cors` writes
/// them on this environment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendCorsRules {
    /// The rules.
    pub rules: Vec<StorageBackendCorsRule>,
}

/// Artifacts of which a storage holds the only copy (`storage_backend_only_copies`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendOnlyCopyList {
    /// The artifacts.
    pub artifacts: Vec<StorageBackendOnlyCopy>,
}

/// The storages of its own an organization registered (`storage_backends`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendList {
    /// Not removed.
    pub backends: Vec<StorageBackend>,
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
    /// Whether it is in the European Union, absent when not known.
    pub eu: Option<bool>,
    /// Whether it is in the European Economic Area or Switzerland, absent when not known.
    pub eea: Option<bool>,
}

/// An access key and its secret key, for one bucket, never those of a compute provider.
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageCredentials {
    /// The access key.
    pub access_key: String,
    /// Its secret key, never given back.
    pub secret_key: String,
}

impl std::fmt::Debug for StorageCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StorageCredentials")
            .field("access_key", &self.access_key)
            .finish_non_exhaustive()
    }
}

/// A bucket to check or register, for `storage_backend_check_new` and `storage_backend_register`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewStorageBackendRequest {
    /// A name to recognize it.
    pub name: String,
    /// `https://...`; plain `http` only for a local address.
    pub endpoint: String,
    /// The region of the bucket.
    pub region: String,
    /// The bucket.
    pub bucket: String,
    /// Prepended to every key, `/`-separated, empty for none, to share a bucket.
    #[serde(default)]
    pub path_prefix: String,
    /// `{endpoint}/{bucket}/{key}` URLs rather than `{bucket}.{endpoint}/{key}`.
    #[serde(default)]
    pub path_style: bool,
    /// Lets Cadence.CI set its CORS rule on the bucket, allowing GET and HEAD from its own sites and
    /// renders only. The bucket's other CORS rules are kept.
    #[serde(default)]
    pub manage_cors: bool,
    /// `primary` when the organization has none yet, `unused` otherwise, when absent. A new primary
    /// makes the previous one `unused`.
    #[serde(default)]
    pub role: Option<StorageBackendRole>,
    /// The keys of the bucket.
    pub credentials: StorageCredentials,
}

/// What to change in a storage, for `storage_backend_update`. What is absent stays as it is.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendUpdateRequest {
    /// A new name.
    #[serde(default)]
    pub name: Option<String>,
    /// A new role; a new primary makes the previous one `unused`.
    #[serde(default)]
    pub role: Option<StorageBackendRole>,
    /// Whether the API sets its CORS rule on the bucket.
    #[serde(default)]
    pub manage_cors: Option<bool>,
    /// Checked before they replace the current ones.
    #[serde(default)]
    pub credentials: Option<StorageCredentials>,
}

/// One step of the check of a bucket.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendCheckStep {
    /// What the step does.
    pub name: String,
    /// Whether it passed.
    pub ok: bool,
    /// What storage answered, when it failed.
    pub detail: Option<String>,
    /// The permission the key needs for it, when it failed.
    pub permission: Option<String>,
}

/// The report of the check of a bucket, step by step.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendCheck {
    /// Every step passed: caches and artifacts can use the backend.
    pub ok: bool,
    /// The steps, in order.
    pub steps: Vec<StorageBackendCheckStep>,
    /// What does not stop caches and artifacts but breaks something else, such as CORS for renders
    /// and downloads built in the browser.
    pub warnings: Vec<String>,
    /// Whether the bucket has Object Lock enabled, none when it couldn't be told.
    #[serde(default)]
    pub object_lock: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cors_rules_are_in_the_s3_json_shape() {
        let rules = StorageBackendCorsRules {
            rules: vec![StorageBackendCorsRule {
                id: "cadence-ci-downloads".to_string(),
                allowed_origins: vec!["https://cadence.ci".to_string()],
                allowed_methods: vec![HttpMethod::Get, HttpMethod::Head],
                expose_headers: vec!["ETag".to_string()],
                max_age_seconds: 3600,
            }],
        };
        assert_eq!(
            serde_json::to_value(&rules).unwrap(),
            serde_json::json!({"rules": [{
                "id": "cadence-ci-downloads",
                "allowed_origins": ["https://cadence.ci"],
                "allowed_methods": ["GET", "HEAD"],
                "expose_headers": ["ETag"],
                "max_age_seconds": 3600,
            }]})
        );
        let back: StorageBackendCorsRules =
            serde_json::from_value(serde_json::to_value(&rules).unwrap()).unwrap();
        assert_eq!(back, rules);
    }
}
