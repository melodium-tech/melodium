use crate::{DateTime, HttpMethod, Uuid};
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

/// An artifact of which a backend holds the only complete copy of a file: removing or forgetting
/// the backend loses it, and is refused while it is locked and not expired.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendOnlyCopy {
    pub artifact_id: Uuid,
    pub run_id: Uuid,
    pub name: String,
    pub locked: bool,
    pub expire_date: Option<DateTime>,
}

/// A CORS rule of this environment, in the S3 JSON shape (`CORSRules` of the AWS CLI, in snake
/// case) so that it can be pasted in the console or the CLI of a bucket set up by hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendCorsRule {
    pub id: String,
    pub allowed_origins: Vec<String>,
    pub allowed_methods: Vec<HttpMethod>,
    pub expose_headers: Vec<String>,
    pub max_age_seconds: u32,
}

/// The CORS rules a bucket needs for browsers to read from it, exactly as `manage_cors` writes
/// them on this environment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendCorsRules {
    pub rules: Vec<StorageBackendCorsRule>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendOnlyCopyList {
    pub artifacts: Vec<StorageBackendOnlyCopy>,
}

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
    pub eu: Option<bool>,
    pub eea: Option<bool>,
}

/// An access key and its secret key, for one bucket, never those of a compute provider.
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageCredentials {
    pub access_key: String,
    pub secret_key: String,
}

impl std::fmt::Debug for StorageCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StorageCredentials")
            .field("access_key", &self.access_key)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewStorageBackendRequest {
    pub name: String,
    /// `https://...`; plain `http` only for a local address.
    pub endpoint: String,
    pub region: String,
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
    pub credentials: StorageCredentials,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendUpdateRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub role: Option<StorageBackendRole>,
    #[serde(default)]
    pub manage_cors: Option<bool>,
    /// Checked before they replace the current ones.
    #[serde(default)]
    pub credentials: Option<StorageCredentials>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendCheckStep {
    pub name: String,
    pub ok: bool,
    /// What storage answered, when it failed.
    pub detail: Option<String>,
    /// The permission the key needs for it, when it failed.
    pub permission: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageBackendCheck {
    /// Every step passed: caches and artifacts can use the backend.
    pub ok: bool,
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
