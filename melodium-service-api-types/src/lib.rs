#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod address;
mod api;
mod artifact;
mod artifact_token;
mod audit;
mod authentication;
mod billing_period;
mod cache;
mod cache_scope;
mod clever_cloud;
mod common;
mod consumption;
mod coupon;
mod distant;
mod domain;
mod execution_cluster;
mod execution_run;
mod image_alias;
mod inventory;
mod limits;
mod misc;
mod money;
mod open_source;
mod organization;
mod organization_artifact;
mod organization_type;
mod payment;
mod plan;
mod project_migration;
mod provenance;
mod provider;
mod recommendation;
mod registration;
mod render;
mod secret;
mod spawn_policy;
mod storage_backend;
mod subscription;
mod token_disclosure;
mod user;
mod user_role;
mod user_state;
mod vex;

pub use address::Address;
pub use api::ApiVersion;
pub use artifact::{
    ArtifactEvent, ArtifactEventKind, ArtifactEventList, ArtifactList, ArtifactUpdateRequest,
};
pub use artifact_token::{
    ArtifactToken, ArtifactTokenList, NewArtifactTokenRequest, NewArtifactTokenResponse,
};
pub use audit::{
    AuditAction, AuditActor, AuditActorKind, AuditChange, AuditEvent, AuditEventList,
    AuditListRequest, AuditTarget, AuditTargetKind,
};
pub use authentication::{
    Authentication, AuthenticationList, AuthenticationResponse, FailedAuthentication,
    FailedAuthenticationList, GenericLogin, OrganizationMfaPolicy, PasswordAuthentication,
    SecondFactorCode, SecondFactorLogin,
};
pub use billing_period::BillingPeriod;
pub use cache::{Cache, CacheList, CacheRestore, CacheRestoreList};
pub use cache_scope::{
    CacheScope, CacheScopeList, CacheScopeUpdateRequest, NewCacheScopeRequest,
    NewCacheScopeResponse,
};
pub use chrono_tz::Tz as TimeZone;
pub use clever_cloud::{
    CleverCloudCharge, CleverCloudChargeEstimate, CleverCloudChargeKind, CleverCloudChargeStatus,
    CleverCloudCharges,
};
pub use codes_iso_3166::part_1::CountryCode;
pub use codes_iso_4217::CurrencyCode;
pub use codes_iso_639::part_1::LanguageCode;
pub use common::{deserialize_lang, from_wire_name, serialize_lang, wire_name, ListRequest};
pub use consumption::{
    BindingNeed, CompareChild, CompareChildSide, ConsumedUnit, ConsumptionAttempt,
    ConsumptionBucket, ConsumptionDimension, ConsumptionGroup, ConsumptionMachine,
    ConsumptionPhase, ConsumptionPhaseKind, ConsumptionResources, ConsumptionSpawn, CostDelta,
    CostDrivers, CostLine, CostStats, CostTotal, ExecutionStats, GroupConsumption,
    GroupRunConsumption, LiveConsumption, LiveResource, MetricSummary, NeedShares,
    OrganizationConsumption, OrganizationConsumptionRequest, ParameterChange, PhaseCost,
    PolicyPremium, PriceKind, PriceUnit, ProgramBaseline, ProgramBucket, ProgramChildConsumption,
    ProgramCompareRequest, ProgramComparison, ProgramConsumption, ProgramConsumptionRequest,
    ProgramEntrypointConsumption, ProgramList, ProgramListRequest, ProgramParameterSet,
    ProgramSummary, ProgramVersionConsumption, ProgramVersionSummary, RemovedOffers,
    RunConsumption, RunMetrics, RunMetricsRequest, ScopeSamples, ServiceCategory, StorageSnapshot,
    StorageSnapshotKind, StorageWritten, StorageWrittenKind, TimeBucket,
};
pub use coupon::CouponRedemptionRequest;
pub use distant::Access;
pub use domain::{
    DomainStatus, OrganizationDomain, OrganizationDomainList, OrganizationDomainRequest,
};
pub use execution_cluster::{
    DetailedExecutionCluster, ExecutionClusterAuthenticationToken,
    ExecutionClusterAuthenticationTokenList, ExecutionClusterList,
    ExecutionClusterListOrganizationRequest, ExecutionClusterRemovalReason, ExecutionPool,
    NewExecutionClusterAuthenticationToken, NewExecutionClusterAuthenticationTokenResponse,
    SimpleExecutionCluster,
};
pub use execution_run::{
    ExecutionReportingChunksDownloadUrls, ExecutionReportingDownloadUrl, ExecutionRun,
    ExecutionRunAuthenticationToken, ExecutionRunAuthenticationTokenList, ExecutionRunContainer,
    ExecutionRunErrorsResponse, ExecutionRunFilters, ExecutionRunGroup, ExecutionRunGroupList,
    ExecutionRunList, ExecutionRunListOrganizationRequest, ExecutionRunListRequest,
    ExecutionRunStatus, NewExecutionRunAuthenticationToken,
    NewExecutionRunAuthenticationTokenResponse, PublicExecutionRun, PublicExecutionRunGroup,
    PublicExecutionRunGroupList, PublicExecutionRunList, RunMachine, RunOutcome, RunProgram,
    RunSource,
};
pub use image_alias::{ImageAlias, ImageAliasBoot, ImageAliasList, ImageAliasRequest};
pub use inventory::{
    ComplianceDocument, ComplianceFlag, ComplianceFlagIncident, ComplianceFlagKind,
    ComplianceFlagList, ComplianceFlagOrigin, CvssVersion, InventoryContainer, InventoryCoverage,
    InventoryCvss, InventoryDataSource, InventoryEngine, InventoryEpss, InventoryEvidence,
    InventoryExport, InventoryExportFormat, InventoryExportRequest, InventoryFinding,
    InventoryFindingPage, InventoryFindingStatus, InventoryFindingsRequest, InventoryLink,
    InventoryListing, InventoryListingStage, InventoryListingSubject, InventoryMachine,
    InventoryMatch, InventoryPackageChange, InventoryPackageChangeKind, InventorySbom,
    InventorySbomKind, InventorySbomSource, InventoryScan, InventorySearchRequest,
    InventorySearchResult, InventoryVex, NewComplianceFlagRequest, RunInventory, SbomWanted,
    VulnerabilityExport, VulnerabilityExportRun, VulnerabilityIncident, VulnerabilityPolicy,
    VulnerabilityPolicyAction, VulnerabilityPolicyRequest, VulnerabilitySeverity,
    VulnerabilitySource, VulnerabilitySourceList,
};
pub use limits::{OrganizationLimits, PlanCatalog, PlanCatalogEntry, PlanKind, PlanLimits};
pub use melodium_api_types::*;
pub use misc::{DemoRegistration, FeedbackForm};
pub use money::{CurrencyMismatch, Money};
pub use open_source::{
    OpenSourceApplication, OpenSourceApplicationList, OpenSourceApplicationRequest,
    OpenSourceApplicationStatus,
};
pub use organization::{
    DetailedOrganization, Organization, OrganizationAuthorizations, OrganizationDisplayName,
    OrganizationInviteArgs, OrganizationList,
};
pub use organization_artifact::{OrganizationArtifactList, OrganizationArtifactListRequest};
pub use organization_type::OrganizationType;
pub use payment::{PaymentMethod, PlanPaymentRequest, PlanPaymentResponse, PlanPaymentSuggestion};
pub use plan::{Plan, PlanList};
pub use project_migration::{
    ProjectMigration, ProjectMigrationList, ProjectMigrationNew, ProjectMigrationStatus,
};
pub use provenance::{ProvenanceAlgorithm, ProvenanceKey, ProvenanceKeyList};
pub use provider::{
    Provider, ProviderApiCall, ProviderApiCallList, ProviderApiCallListOrganizationRequest,
    ProviderApiCallListRequest, ProviderAuthentication, ProviderAuthenticationCredentials,
    ProviderAuthenticationDetails, ProviderAuthenticationList, ProviderAuthenticationRequest,
    ProviderAuthenticationZonesRequest, ProviderCallOrigin, ProviderImageInfo, ProviderImageList,
    ProviderInstanceIdentifier, ProviderInstanceInfo, ProviderInstanceList,
    ProviderInstanceListOrganizationRequest, ProviderInstanceListRequest, ProviderInstanceTypeInfo,
    ProviderInstanceTypeList, ProviderLocation, ProviderNames, ProviderNaming, ProviderPermission,
    ProviderPermissionReport, ProviderPermissionStatus, ProviderResource, ProviderResourceKind,
    ProviderResourceList, ProviderResourceListOrganizationRequest, ProviderResourceListRequest,
    ProviderZone, ProviderZoneKind, ProviderZones, ProviderZonesRequest, ReleaseByHandOutcome,
    ReleaseByHandRequest, ReleaseByHandResponse, PROVIDER_NAMINGS, RESERVED_PROVIDER_NAMINGS,
};
pub use recommendation::{
    CacheMissesEvidence, CpuMemory, FailedSpawnsEvidence, PricedType, Recommendation,
    RecommendationEvidence, RecommendationKind, RecommendationList, RecommendationScope,
    RegressionEvidence, RegressionMeasure, RightSizingEvidence, RoundingEvidence,
    StuckReleaseEvidence,
};
pub use registration::{
    AddressRegistration, GenericRegistration, NewUserRegistration, OrganizationRegistration,
    UserRegistration,
};
pub use render::RenderGrant;
pub use secret::{
    NamedSecretAccess, NewSecretRequest, NewSecretRuleRequest, NewSecretVersionRequest,
    OrganizationSecretAccessList, OrganizationSecretAccessListRequest, RunSecretAccessList, Secret,
    SecretAccess, SecretAccessKind, SecretAccessList, SecretList, SecretRule, SecretRuleList,
    SecretUpdateRequest, SecretUsage, SecretValue,
};
pub use spawn_policy::{
    default_attempts, default_currencies, NewSpawnPolicyVersion, OfferSelector, PolicyIssue,
    PriceCurrency, Ranking, RuleEffect, RunCondition, SpawnDecision, SpawnDecisionDetail,
    SpawnDecisionList, SpawnDecisionListRequest, SpawnDecisionOffer, SpawnDecisionOutcome,
    SpawnLimits, SpawnOfferBoot, SpawnPolicy, SpawnPolicyActivation, SpawnPolicyReplay,
    SpawnPolicyReplayRequest, SpawnPolicyState, SpawnPolicyTestOffer, SpawnPolicyTestRemoval,
    SpawnPolicyTestRequest, SpawnPolicyTestResult, SpawnPolicyVersion, SpawnPolicyVersionSaved,
    SpawnReplayChoice, SpawnReplayCost, SpawnReplayDecision, SpawnReplayExclusion,
    SpawnReplayExclusions, SpawnReplayRemoval, SpawnReplayTotal, SpawnRule, UnknownPrice,
    WorkerPort,
};
pub use storage_backend::{
    NewStorageBackendRequest, StorageBackend, StorageBackendCheck, StorageBackendCheckStep,
    StorageBackendCorsRule, StorageBackendCorsRules, StorageBackendKind, StorageBackendList,
    StorageBackendOnlyCopy, StorageBackendOnlyCopyList, StorageBackendRole, StorageBackendStatus,
    StorageBackendUpdateRequest, StorageCredentials, StorageRegion,
};
pub use subscription::{Subscription, SubscriptionList};
pub use token_disclosure::{
    TokenCheck, TokenDisclosure, TokenDisclosureKind, TokenDisclosureList, TokenDisclosureOutcome,
    TokenDisclosureReporter, TokenRevocationRequest,
};
pub use user::{DetailedUser, SetPassword, User, UserProfile};
pub use user_role::{
    MemberRole, MemberRoleChange, UserRole, UserRoleOrganization, UserRoleOrganizationList,
};
pub use user_state::UserState;
pub use vex::{
    NewVexStatementRequest, VexJustification, VexStatement, VexStatementList, VexStatus,
};

#[cfg(test)]
mod unknown_values {
    use super::*;

    /// A value from a newer API reads as `Unknown`, not as an error.
    #[test]
    fn an_unknown_string_reads_as_unknown() {
        fn check<
            T: serde::de::DeserializeOwned + serde::Serialize + PartialEq + std::fmt::Debug,
        >(
            unknown: T,
        ) {
            for text in ["not a name".to_string(), wire_name(&unknown)] {
                let read: T = serde_json::from_value(serde_json::Value::from(text)).unwrap();
                assert_eq!(read, unknown);
            }
            assert_eq!(from_wire_name::<T>("not a name"), None);
        }
        check(OrganizationType::Unknown);
        check(ServiceMode::Unknown);
        check(UserRole::Unknown);
        check(UserState::Unknown);
        check(TokenDisclosureKind::Unknown);
        check(Provider::Unknown);
        check(ProviderResourceKind::Unknown);
        check(ProviderCallOrigin::Unknown);
        check(ProviderPermissionStatus::Unknown);
        check(InventoryListingStage::Unknown);
        check(InventoryListingSubject::Unknown);
        check(InventoryPackageChangeKind::Unknown);
        check(InventorySbomKind::Unknown);
        check(InventorySbomSource::Unknown);
        check(InventoryCoverage::Unknown);
        check(InventoryFindingStatus::Unknown);
        check(CvssVersion::Unknown);
        check(ExecutionClusterRemovalReason::Unknown);
        check(StorageBackendKind::Unknown);
        check(ProvenanceAlgorithm::Unknown);
        check(ServiceCategory::Unknown);
        check(ConsumedUnit::Unknown);
        check(BindingNeed::Unknown);
        check(StorageWrittenKind::Unknown);
        check(StorageSnapshotKind::Unknown);
        check(RecommendationKind::Unknown);
        check(RegressionMeasure::Unknown);
    }
}
