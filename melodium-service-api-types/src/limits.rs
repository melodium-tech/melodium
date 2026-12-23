//! The kinds of plans, what they allow, and what an organization uses of them.

use serde::{Deserialize, Serialize};

/// The kind of a plan, as the API treats it. Stored plan names are free strings (core staff and
/// partner integrations create plans too), so everything that behaves differently by plan goes
/// through its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PlanKind {
    /// No active plan.
    #[serde(rename = "none")]
    NoPlan,
    /// The plan of the beta.
    Beta,
    /// The Basic plan, sold.
    Basic,
    /// The Pro plan, sold.
    Pro,
    /// Provisioned and billed by Clever Cloud: any of its plans other than the two below.
    CleverCloud,
    /// Clever Cloud's `clever_cloud_basic`, with Basic's limits.
    CleverCloudBasic,
    /// Clever Cloud's `clever_cloud_pro`, with Pro's limits.
    CleverCloudPro,
    /// Free, granted to open-source projects after review.
    OpenSource,
    /// Free trial of Pro, granted by redeeming a coupon. It has Pro's limits.
    Trial,
    /// Any other name, e.g. one registered by core staff.
    Other,
    /// A kind this version does not know.
    #[serde(other)]
    Unknown,
}

/// What an organization holding a plan may keep. Where an organization holds several active plans,
/// each limit is the highest of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanLimits {
    /// Secrets of its own (run secrets, not the platform ones kept for its integrations).
    pub max_secrets: u64,
    /// Bytes managed for the organization, wherever they are kept: caches and artifacts on the
    /// Cadence.CI bucket and on storages of its own, each object counted once, and run reports.
    pub managed_storage_bytes: u64,
    /// Bytes it may keep on the Cadence.CI bucket, the common one. Part of the above.
    pub bucket_storage_bytes: u64,
    /// Storages of its own it may connect, whatever their role.
    pub max_own_storages: u64,
    /// Days run records and artifacts are kept by default. Artifacts are never kept less than 90
    /// days by default, whatever this is: it is the plan's own number, as sold.
    pub retention_days: u32,
    /// Days raw usage samples of runs are kept; their summaries stay with the run (#204).
    #[serde(default)]
    pub metrics_retention_days: u32,
}

/// A plan of the catalog, with what it allows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanCatalogEntry {
    /// `none` for an organization without an active plan, else the name of the plan.
    pub plan_kind: PlanKind,
    /// What an organization holding it may keep.
    pub limits: PlanLimits,
}

/// The plans anyone can hold or buy and what they allow, for pricing pages. Without
/// authentication.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanCatalog {
    /// No plan first, then the plans in the order they are sold.
    pub plans: Vec<PlanCatalogEntry>,
}

/// An organization's limits and what it uses of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationLimits {
    /// Its most generous active plan, `none` without any.
    pub plan_kind: PlanKind,
    /// Secrets of its own it may hold.
    pub max_secrets: u64,
    /// The secrets the limit counts: run secrets, not removed ones, not the platform ones.
    pub secrets: u64,
    /// Bytes that may be managed for it, wherever they are kept.
    pub managed_storage_bytes: u64,
    /// Bytes managed for it, as the check of its limit counts them: caches and artifacts wherever
    /// they are kept, each object once and pending uploads included, and the reports of runs
    /// ended a few minutes ago or more.
    pub managed_used_bytes: u64,
    /// Bytes it may keep on the Cadence.CI bucket, part of the above.
    pub bucket_storage_bytes: u64,
    /// Bytes it keeps on the Cadence.CI bucket (pending uploads included).
    pub bucket_used_bytes: u64,
    /// Storages of its own it may connect.
    pub max_own_storages: u64,
    /// Storages of its own, not removed, whatever their role. An organization may have more than
    /// its plan allows after a downgrade: they keep working, only a new one is refused.
    pub own_storages: u64,
    /// Days run records and artifacts are kept by default.
    pub retention_days: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_are_snake_case_and_none_is_none() {
        assert_eq!(
            serde_json::to_string(&PlanKind::NoPlan).unwrap(),
            r#""none""#
        );
        assert_eq!(
            serde_json::to_string(&PlanKind::OpenSource).unwrap(),
            r#""open_source""#
        );
        assert_eq!(
            serde_json::to_string(&PlanKind::CleverCloud).unwrap(),
            r#""clever_cloud""#
        );
        assert_eq!(
            serde_json::from_str::<PlanKind>(r#""none""#).unwrap(),
            PlanKind::NoPlan
        );
    }

    #[test]
    fn a_kind_from_a_newer_server_is_unknown() {
        assert_eq!(
            serde_json::from_str::<PlanKind>(r#""enterprise""#).unwrap(),
            PlanKind::Unknown
        );
    }

    #[test]
    fn limits_wire_format() {
        let limits: OrganizationLimits = serde_json::from_str(
            r#"{"plan_kind":"pro","max_secrets":500,"secrets":3,
                "managed_storage_bytes":20000000000000,"managed_used_bytes":2048,
                "bucket_storage_bytes":100000000000,"bucket_used_bytes":1024,
                "max_own_storages":15,"own_storages":2,"retention_days":3680}"#,
        )
        .unwrap();
        assert_eq!(limits.plan_kind, PlanKind::Pro);
        assert_eq!(limits.managed_storage_bytes, 20_000_000_000_000);
        assert_eq!(limits.bucket_used_bytes, 1024);

        let json = serde_json::to_value(&limits).unwrap();
        assert_eq!(json["secrets"], 3);
        assert_eq!(json["retention_days"], 3680);
        assert_eq!(json["max_own_storages"], 15);
    }

    #[test]
    fn catalog_wire_format() {
        let catalog = PlanCatalog {
            plans: vec![PlanCatalogEntry {
                plan_kind: PlanKind::NoPlan,
                limits: PlanLimits {
                    max_secrets: 10,
                    managed_storage_bytes: 100_000_000_000,
                    bucket_storage_bytes: 10_000_000_000,
                    max_own_storages: 1,
                    retention_days: 120,
                    metrics_retention_days: 30,
                },
            }],
        };
        let json = serde_json::to_value(&catalog).unwrap();
        assert_eq!(json["plans"][0]["plan_kind"], "none");
        assert_eq!(
            json["plans"][0]["limits"]["bucket_storage_bytes"],
            10_000_000_000u64
        );
        assert_eq!(
            serde_json::from_value::<PlanCatalog>(json).unwrap(),
            catalog
        );
    }
}
