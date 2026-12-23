//! The audit log of an organization: who changed what, and when.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// What was done. Its name starts with what it was done on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AuditAction {
    /// A run token was created.
    RunTokenCreated,
    /// A run token was revoked.
    RunTokenRevoked,
    /// A cluster token was created.
    ClusterTokenCreated,
    /// A cluster token was revoked.
    ClusterTokenRevoked,
    /// An artifact token was created.
    ArtifactTokenCreated,
    /// An artifact token was revoked.
    ArtifactTokenRevoked,
    /// A version of the spawn policy was written.
    SpawnPolicyVersionSaved,
    /// A version of the spawn policy was made active.
    SpawnPolicyActivated,
    /// The spawn policy stopped applying.
    SpawnPolicyDeactivated,
    /// An image alias was set on a provider.
    ImageAliasSet,
    /// An image alias was removed from a provider.
    ImageAliasRemoved,
    /// A storage of its own was registered.
    StorageBackendAdded,
    /// A storage of its own was changed.
    StorageBackendUpdated,
    /// A storage of its own was removed.
    StorageBackendRemoved,
    /// A cache scope was created.
    CacheScopeCreated,
    /// A cache scope was changed.
    CacheScopeUpdated,
    /// The token of a cache scope was replaced.
    CacheScopeRotated,
    /// A cache scope was removed.
    CacheScopeRemoved,
    /// A secret was created.
    SecretCreated,
    /// A new value of a secret was written.
    SecretVersioned,
    /// The description or public access of a secret was changed.
    SecretUpdated,
    /// A secret was removed.
    SecretDeleted,
    /// A rule on secrets was added.
    SecretRuleCreated,
    /// A rule on secrets was removed.
    SecretRuleDeleted,
    /// A VEX statement was stated.
    VexStatementWritten,
    /// A VEX statement was revoked.
    VexStatementRevoked,
    /// The vulnerability policy was set.
    VulnerabilityPolicySet,
    /// The vulnerability policy was removed.
    VulnerabilityPolicyRemoved,
    /// Something was flagged as compromised.
    ComplianceFlagSet,
    /// A compliance flag was removed.
    ComplianceFlagRemoved,
    /// Someone was invited.
    MemberInvited,
    /// An account was created as a member.
    MemberAdded,
    /// The role of a member was changed.
    MemberRoleChanged,
    /// A member was removed.
    MemberRemoved,
    /// A second factor became required of the members.
    SecondFactorRequired,
    /// A second factor stopped being required.
    SecondFactorLifted,
    /// Provider credentials were registered.
    CloudAccountAdded,
    /// Provider credentials were removed.
    CloudAccountRemoved,
    /// A plan was bought, or granted by a coupon.
    PlanSubscribed,
    /// A plan was ended by core staff.
    PlanEnded,
    /// An organization was created.
    OrganizationCreated,
    /// Core staff removed a member's second factor.
    SecondFactorReset,
    /// A coupon was created.
    CouponCreated,
    /// A coupon was deactivated.
    CouponDeactivated,
    /// Core staff resolved a Clever Cloud charge left unsettled.
    CleverCloudChargeResolved,
    /// The key sealing the secrets was rotated.
    SecretStoreKeyRotated,
    /// The key signing provenance was rotated.
    ProvenanceKeyRotated,
    /// An open-source plan application was rejected.
    OpenSourceApplicationRejected,
    /// A provider price was added.
    ProviderPriceAdded,
    /// A provider billing rule was added.
    BillingRuleAdded,
    /// An email domain was declared.
    DomainAdded,
    /// An email domain was verified.
    DomainVerified,
    /// An email domain was removed.
    DomainRemoved,
    /// An email domain lost its verification, its record missing for too long.
    DomainSuspended,
    /// An action this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// What an audit event was done on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AuditTargetKind {
    /// A run token.
    RunToken,
    /// A cluster token.
    ClusterToken,
    /// An artifact token.
    ArtifactToken,
    /// The spawn policy, or one of its versions.
    SpawnPolicy,
    /// An image alias.
    ImageAlias,
    /// A storage of its own.
    StorageBackend,
    /// A cache scope.
    CacheScope,
    /// A secret.
    Secret,
    /// A rule on secrets.
    SecretRule,
    /// A VEX statement.
    VexStatement,
    /// The vulnerability policy.
    VulnerabilityPolicy,
    /// A compliance flag.
    ComplianceFlag,
    /// A member, or someone invited.
    Member,
    /// The organization itself.
    Organization,
    /// Provider credentials.
    CloudAccount,
    /// A plan.
    Plan,
    /// A coupon.
    Coupon,
    /// A Clever Cloud charge.
    CleverCloudCharge,
    /// The key sealing the secrets.
    SecretStoreKey,
    /// The key signing provenance.
    ProvenanceKey,
    /// An open-source plan application.
    OpenSourceApplication,
    /// A provider price.
    ProviderPrice,
    /// A provider billing rule.
    BillingRule,
    /// An email domain.
    Domain,
    /// A kind this version of the types does not know.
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
    /// As a member of the organization.
    Member,
    /// As core staff.
    CoreStaff,
    /// A kind this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// Who did what an audit event records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditActor {
    /// The id of the user.
    pub user_id: Uuid,
    /// The name and email the user had then.
    pub name: String,
    /// Their email address then.
    pub email: String,
    /// Whether they acted as a member or as core staff.
    pub kind: AuditActorKind,
}

/// What an audit event was done on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditTarget {
    /// What kind of thing it is.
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
    /// The name of the field.
    pub field: String,
    /// Its value before, absent when it had none.
    pub from: Option<String>,
    /// Its value after, absent when it has none.
    pub to: Option<String>,
}

/// A change made to an organization, as its audit log records it (`organization_audit`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditEvent {
    /// The id of the event.
    pub id: Uuid,
    /// When it happened.
    pub date: DateTime,
    /// Who did it.
    pub actor: AuditActor,
    /// What was done.
    pub action: AuditAction,
    /// What it was done on.
    pub target: AuditTarget,
    /// The address the request came from, absent when unknown.
    pub source_ip: Option<String>,
    /// The fields that changed, empty when the action says it all.
    pub changes: Vec<AuditChange>,
}

/// Latest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditEventList {
    /// The events.
    pub events: Vec<AuditEvent>,
}

/// The filters of the audit log and of its export, and the page of the log.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuditListRequest {
    /// Only the events of this user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<Uuid>,
    /// Only the events of this action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<AuditAction>,
    /// Only the events on this kind of thing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_kind: Option<AuditTargetKind>,
    /// Only the events on this target.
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
    /// How many events to skip, none when absent. Not for the export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}
