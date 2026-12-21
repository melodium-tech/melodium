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
    Beta,
    Basic,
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanCatalogEntry {
    /// `none` for an organization without an active plan, else the name of the plan.
    pub plan_kind: PlanKind,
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
