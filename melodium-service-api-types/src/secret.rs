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
pub struct SecretList {
    pub list: Vec<Secret>,
}

/// A value to store, as text or as base64 for binary values. `Debug` never shows it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum SecretValue {
    Text(String),
    Base64(String),
}

impl core::fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SecretValue::Text(_) => write!(f, "Text(<redacted>)"),
            SecretValue::Base64(_) => write!(f, "Base64(<redacted>)"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewSecretRequest {
    pub name: String,
    pub description: Option<String>,
    pub value: SecretValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewSecretVersionRequest {
    pub value: SecretValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretUpdateRequest {
    /// An empty description removes it.
    pub description: Option<String>,
    pub allow_public_runs: Option<bool>,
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretRuleList {
    pub list: Vec<SecretRule>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewSecretRuleRequest {
    pub prefix: String,
    pub required_tags: Vec<String>,
    pub runs_can_write: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum SecretAccessKind {
    Read,
    Write,
    Denied,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretAccess {
    pub id: Uuid,
    pub secret_id: Uuid,
    pub secret_version_id: Option<Uuid>,
    pub execution_run_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub access_date: DateTime,
    pub kind: SecretAccessKind,
    /// Why it was denied, never a value.
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretAccessList {
    pub list: Vec<SecretAccess>,
}

/// An access to a secret with the secret's name, for the places listing accesses of several secrets.
/// Never a value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NamedSecretAccess {
    pub id: Uuid,
    pub secret_id: Uuid,
    /// The secret's name when it was accessed. Several secrets can have had the same name, one
    /// after the other: `secret_id` tells them apart.
    pub secret_name: String,
    pub secret_usage: SecretUsage,
    /// The secret was removed since: its accesses are kept.
    pub secret_removed: bool,
    pub secret_version_id: Option<Uuid>,
    pub execution_run_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub access_date: DateTime,
    pub kind: SecretAccessKind,
    /// Why it was denied, never a value.
    pub reason: Option<String>,
}

/// What one run read, wrote or was refused, oldest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunSecretAccessList {
    pub list: Vec<NamedSecretAccess>,
    /// The run did more than the list holds: it ends at the 1,000th access.
    #[serde(default)]
    pub truncated: bool,
}

/// Which accesses to list across an organization's secrets, and which page of them. Every filter
/// is optional and they add up.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationSecretAccessListRequest {
    /// Accesses to skip.
    #[serde(default)]
    pub offset: Option<u32>,
    /// At most 500, 100 when absent.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Only accesses at or before this date.
    #[serde(default)]
    pub before: Option<DateTime>,
    #[serde(default)]
    pub kind: Option<SecretAccessKind>,
    /// Only what this run did.
    #[serde(default)]
    pub execution_run_id: Option<Uuid>,
    /// Only what this member did.
    #[serde(default)]
    pub user_id: Option<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationSecretAccessList {
    /// Newest first.
    pub list: Vec<NamedSecretAccess>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_never_shows_values() {
        let request = NewSecretRequest {
            name: "prod/db".to_string(),
            description: None,
            value: SecretValue::Text("hunter2".to_string()),
        };
        let shown = format!("{request:?}");
        assert!(shown.contains("prod/db"));
        assert!(!shown.contains("hunter2"));

        let version = NewSecretVersionRequest {
            value: SecretValue::Base64("aHVudGVyMg==".to_string()),
        };
        assert!(!format!("{version:?}").contains("aHVudGVyMg=="));
    }

    #[test]
    fn values_are_tagged_in_json() {
        let value: SecretValue = serde_json::from_str(r#"{"text":"hunter2"}"#).unwrap();
        assert_eq!(value, SecretValue::Text("hunter2".to_string()));
        let value: SecretValue = serde_json::from_str(r#"{"base64":"aHVudGVyMg=="}"#).unwrap();
        assert_eq!(value, SecretValue::Base64("aHVudGVyMg==".to_string()));
    }

    #[test]
    fn named_accesses_hold_a_name_and_never_a_value() {
        let access: NamedSecretAccess = serde_json::from_str(
            r#"{"id":"00000000-0000-0000-0000-000000000001",
                "secret_id":"00000000-0000-0000-0000-000000000002",
                "secret_name":"prod/db","secret_usage":"run","secret_removed":true,
                "secret_version_id":null,
                "execution_run_id":"00000000-0000-0000-0000-000000000003","user_id":null,
                "access_date":"2026-11-05T10:00:00Z","kind":"denied","reason":"no rule"}"#,
        )
        .unwrap();
        assert_eq!(access.secret_name, "prod/db");
        assert!(access.secret_removed);
        assert_eq!(access.kind, SecretAccessKind::Denied);
        let json = serde_json::to_value(&access).unwrap();
        assert!(json.get("value").is_none());
    }

    #[test]
    fn access_filters_are_optional() {
        let request: OrganizationSecretAccessListRequest = serde_json::from_str("{}").unwrap();
        assert!(request.kind.is_none() && request.user_id.is_none());
        let request: OrganizationSecretAccessListRequest = serde_json::from_str(
            r#"{"kind":"write","execution_run_id":"00000000-0000-0000-0000-000000000003"}"#,
        )
        .unwrap();
        assert_eq!(request.kind, Some(SecretAccessKind::Write));
        assert!(request.execution_run_id.is_some());
    }

    #[test]
    fn run_accesses_without_the_flag_are_not_truncated() {
        let list: RunSecretAccessList = serde_json::from_str(r#"{"list":[]}"#).unwrap();
        assert!(!list.truncated);
    }
}
