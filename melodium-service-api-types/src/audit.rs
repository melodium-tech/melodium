use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// What was done. Its name starts with what it was done on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AuditAction {
    RunTokenCreated,
    RunTokenRevoked,
    ClusterTokenCreated,
    ClusterTokenRevoked,
    ArtifactTokenCreated,
    ArtifactTokenRevoked,
    SpawnPolicyVersionSaved,
    SpawnPolicyActivated,
    SpawnPolicyDeactivated,
    ImageAliasSet,
    ImageAliasRemoved,
    StorageBackendAdded,
    StorageBackendUpdated,
    StorageBackendRemoved,
    CacheScopeCreated,
    CacheScopeUpdated,
    CacheScopeRotated,
    CacheScopeRemoved,
    SecretCreated,
    SecretVersioned,
    SecretUpdated,
    SecretDeleted,
    SecretRuleCreated,
    SecretRuleDeleted,
    VexStatementWritten,
    VexStatementRevoked,
    VulnerabilityPolicySet,
    VulnerabilityPolicyRemoved,
    ComplianceFlagSet,
    ComplianceFlagRemoved,
    MemberInvited,
    MemberAdded,
    MemberRoleChanged,
    MemberRemoved,
    SecondFactorRequired,
    SecondFactorLifted,
    CloudAccountAdded,
    CloudAccountRemoved,
    PlanSubscribed,
    PlanEnded,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AuditTargetKind {
    RunToken,
    ClusterToken,
    ArtifactToken,
    SpawnPolicy,
    ImageAlias,
    StorageBackend,
    CacheScope,
    Secret,
    SecretRule,
    VexStatement,
    VulnerabilityPolicy,
    ComplianceFlag,
    Member,
    Organization,
    CloudAccount,
    Plan,
    #[serde(other)]
    Unknown,
}

/// Whether the actor acted as a member of the organization, or as core staff.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AuditActorKind {
    Member,
    CoreStaff,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditActor {
    pub user_id: Uuid,
    /// The name and email the user had then.
    pub name: String,
    pub email: String,
    pub kind: AuditActorKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditTarget {
    pub kind: AuditTargetKind,
    /// Filtering on it gives the history of the target. Image aliases, which have none, are
    /// told apart by their name.
    pub id: Option<Uuid>,
    /// Its name when the event happened.
    pub name: String,
}

/// A field that changed. Secret values and tokens are never in them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditChange {
    pub field: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditEvent {
    pub id: Uuid,
    pub date: DateTime,
    pub actor: AuditActor,
    pub action: AuditAction,
    pub target: AuditTarget,
    pub source_ip: Option<String>,
    pub changes: Vec<AuditChange>,
}

/// Latest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditEventList {
    pub events: Vec<AuditEvent>,
}

/// The filters of the audit log and of its export, and the page of the log.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<AuditAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_kind: Option<AuditTargetKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_id: Option<Uuid>,
    /// From this date included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<DateTime>,
    /// Until this date excluded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<DateTime>,
    /// Events of the page, 100 by default, 500 at most. Not for the export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}
