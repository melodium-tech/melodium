//! Secrets of an organization, their rules and accesses.

use crate::{DateTime, SecretVersionInfo, Uuid};
use serde::{Deserialize, Serialize};

/// What a secret is for.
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

/// A secret of an organization, without its value: no answer ever holds a value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Secret {
    /// The id of the secret.
    pub id: Uuid,
    /// The organization it belongs to.
    pub organization_id: Uuid,
    /// Path-like, e.g. `prod/db-password`. Not secret: names appear in program dumps, which are
    /// public for public runs.
    pub name: String,
    /// Its description, absent when it has none.
    pub description: Option<String>,
    /// What it is for.
    pub usage: SecretUsage,
    /// Whether public runs may read it.
    pub allow_public_runs: bool,
    /// When it was created.
    pub added_date: DateTime,
    /// The version runs read, if any.
    pub latest_version: Option<SecretVersionInfo>,
}

/// The secrets of an organization (`secrets`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretList {
    /// The secrets.
    pub list: Vec<Secret>,
}

/// A value to store, as text or as base64 for binary values. `Debug` never shows it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum SecretValue {
    /// A value as text.
    Text(String),
    /// A binary value, as standard base64.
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

/// A secret to create, for `secret_create`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewSecretRequest {
    /// Its name: segments of letters, digits, `_`, `.` and `-` separated by `/`.
    pub name: String,
    /// Its description, if any.
    pub description: Option<String>,
    /// Its first value, at most 64 KiB.
    pub value: SecretValue,
}

/// A new value of a secret, for `secret_new_version`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewSecretVersionRequest {
    /// The value, at most 64 KiB.
    pub value: SecretValue,
}

/// What to change in a secret, for `secret_update`. What is absent stays as it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretUpdateRequest {
    /// An empty description removes it.
    pub description: Option<String>,
    /// Whether public runs may read it.
    pub allow_public_runs: Option<bool>,
}

/// A rule deciding which runs read and write which secrets of an organization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretRule {
    /// The id of the rule.
    pub id: Uuid,
    /// The organization it belongs to.
    pub organization_id: Uuid,
    /// Applies to the secrets named `prefix` or `prefix/...`; empty applies to every secret.
    pub prefix: String,
    /// Tags a run must hold, as do the runs that started it, to read or write matching secrets.
    pub required_tags: Vec<String>,
    /// Whether runs may write matching secrets.
    pub runs_can_write: bool,
    /// When it was added.
    pub added_date: DateTime,
}

/// The rules on the secrets of an organization (`secret_rules`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretRuleList {
    /// The rules.
    pub list: Vec<SecretRule>,
}

/// A rule to add, for `secret_rule_create`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewSecretRuleRequest {
    /// The secrets it applies to: those named so or under it, every secret when empty.
    pub prefix: String,
    /// Tags a run, and every run that started it, must hold.
    pub required_tags: Vec<String>,
    /// Whether runs may write matching secrets.
    pub runs_can_write: bool,
}

/// What an access to a secret was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum SecretAccessKind {
    /// A read of its value.
    Read,
    /// A write of a new value.
    Write,
    /// A refusal, with its reason.
    Denied,
}

/// A read, write or refusal of one secret (`secret_accesses`). Never a value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretAccess {
    /// The id of the access.
    pub id: Uuid,
    /// The secret.
    pub secret_id: Uuid,
    /// The version read or written, absent for a refusal.
    pub secret_version_id: Option<Uuid>,
    /// The run that accessed it, absent when a member did.
    pub execution_run_id: Option<Uuid>,
    /// The member who accessed it, absent when a run did.
    pub user_id: Option<Uuid>,
    /// When it happened.
    pub access_date: DateTime,
    /// What it was.
    pub kind: SecretAccessKind,
    /// Why it was denied, never a value.
    pub reason: Option<String>,
}

/// Accesses to one secret, the newest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretAccessList {
    /// The accesses.
    pub list: Vec<SecretAccess>,
}

/// An access to a secret with the secret's name, for the places listing accesses of several secrets.
/// Never a value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NamedSecretAccess {
    /// The id of the access.
    pub id: Uuid,
    /// The secret.
    pub secret_id: Uuid,
    /// The secret's name when it was accessed. Several secrets can have had the same name, one
    /// after the other: `secret_id` tells them apart.
    pub secret_name: String,
    /// What the secret is for.
    pub secret_usage: SecretUsage,
    /// The secret was removed since: its accesses are kept.
    pub secret_removed: bool,
    /// The version read or written, absent for a refusal.
    pub secret_version_id: Option<Uuid>,
    /// The run that accessed it, absent when a member did.
    pub execution_run_id: Option<Uuid>,
    /// The member who accessed it, absent when a run did.
    pub user_id: Option<Uuid>,
    /// When it happened.
    pub access_date: DateTime,
    /// What it was.
    pub kind: SecretAccessKind,
    /// Why it was denied, never a value.
    pub reason: Option<String>,
}

/// What one run read, wrote or was refused, oldest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunSecretAccessList {
    /// The accesses.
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
    /// Only accesses of this kind.
    #[serde(default)]
    pub kind: Option<SecretAccessKind>,
    /// Only what this run did.
    #[serde(default)]
    pub execution_run_id: Option<Uuid>,
    /// Only what this member did.
    #[serde(default)]
    pub user_id: Option<Uuid>,
}

/// Accesses across the secrets of an organization (`organization_secret_accesses`).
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
