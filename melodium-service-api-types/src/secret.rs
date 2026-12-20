use crate::{DateTime, SecretVersionInfo, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum SecretUsage {
    /// Readable by the organization's runs, under the rules.
    Run,
    /// Only read by the API itself (provider credentials, integrations), managed where it is used.
    Platform,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Secret {
    pub id: Uuid,
    pub organization_id: Uuid,
    /// Path-like, e.g. `prod/db-password`. Not secret: names appear in program dumps, which are
    /// public for public runs.
    pub name: String,
    pub description: Option<String>,
    pub usage: SecretUsage,
    pub allow_public_runs: bool,
    pub added_date: DateTime,
    /// The version runs read, if any.
    pub latest_version: Option<SecretVersionInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretRule {
    pub id: Uuid,
    pub organization_id: Uuid,
    /// Applies to the secrets named `prefix` or `prefix/...`; empty applies to every secret.
    pub prefix: String,
    /// Tags a run must hold, as do the runs that started it, to read or write matching secrets.
    pub required_tags: Vec<String>,
    /// Whether runs may write matching secrets.
    pub runs_can_write: bool,
    pub added_date: DateTime,
}
