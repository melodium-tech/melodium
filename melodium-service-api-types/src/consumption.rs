use crate::{CurrencyCode, DateTime, MetricCapacity, MetricSample, Money, Provider, Uuid};
use melodium_share::RawValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a cost line pays for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ServiceCategory {
    Compute,
    Storage,
    Network,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// What a cost line's quantity counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ConsumedUnit {
    Server,
    Address,
    #[serde(rename = "gb")]
    Gb,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// The resource a run used the largest share of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BindingNeed {
    Cpu,
    Memory,
    Storage,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// What a run wrote to storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum StorageWrittenKind {
    Reports,
    Artifact,
    Cache,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// What an organization stored on a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum StorageSnapshotKind {
    Artifacts,
    Caches,
    Reports,
    Managed,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// What a price or a billing rule is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum PriceKind {
    /// A server or an application, priced per hour.
    Server,
    /// A volume, priced per GB.
    Volume,
    /// A public address, priced per hour.
    Address,
    /// A dedicated host (Mac), priced per hour.
    Host,
}

/// What a unit price is for: an hour of the resource, or of a GB of it, or a month of a GB.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum PriceUnit {
    Hour,
    GbHour,
    GbMonth,
}

impl PriceUnit {
    pub fn as_str(&self) -> &'static str {
        match self {
            PriceUnit::Hour => "hour",
            PriceUnit::GbHour => "gb_hour",
            PriceUnit::GbMonth => "gb_month",
        }
    }

    pub fn parse(unit: &str) -> Option<Self> {
        match unit {
            "hour" => Some(PriceUnit::Hour),
            "gb_hour" => Some(PriceUnit::GbHour),
            "gb_month" => Some(PriceUnit::GbMonth),
            _ => None,
        }
    }
}

/// CPU, memory and storage: what a run asked for (engine and containers summed, as the selection
/// matched them) or what its machine had.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionResources {
    pub cpu_mcpu: u64,
    pub memory_mb: u64,
    pub storage_mb: u64,
}

/// The machine a run ran on, as its spawn recorded it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionMachine {
    pub spawn_id: Uuid,
    pub provider: Provider,
    pub credential_name: String,
    pub zone: String,
    pub instance_type: String,
    pub vcpu: u32,
    pub memory_mb: u64,
    pub storage_mb: u64,
    /// As the provider emitted it when selected, never converted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hourly_price: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_currency: Option<CurrencyCode>,
}

/// A phase of a run's life, from its request to the end of its billed time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ConsumptionPhaseKind {
    /// Requested, not spawned yet (selection, policy, waiting).
    Queued,
    /// A spawn that didn't end up running the run.
    Attempt,
    /// From the spawn to the server's creation.
    Provisioning,
    /// From the server's creation to its first call to the platform.
    Booting,
    /// Engine, images and containers, until the engine said it started.
    SettingUp,
    Executing,
    /// From the run's end to the server's release.
    Releasing,
    /// Billed after the release: the provider's minimum and rounding.
    RoundingTail,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionPhase {
    pub kind: ConsumptionPhaseKind,
    pub start: DateTime,
    /// None while it lasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<DateTime>,
    /// Up to `end`, or up to now while it lasts.
    pub seconds: i64,
}

/// A spawn of a run, the one it ran on or an earlier attempt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionSpawn {
    pub spawn_id: Uuid,
    pub provider: Provider,
    pub zone: String,
    pub spawn_date: DateTime,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub released_date: Option<DateTime>,
    /// The spawn the run ran on.
    pub ran: bool,
}

/// What one spawn attempt of a run decided and how it ended (`spawn_decisions`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionAttempt {
    pub attempt: u16,
    pub outcome: super::SpawnDecisionOutcome,
    /// The offer tried, as recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<super::SpawnDecisionOffer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spawn_error: Option<String>,
    pub date: DateTime,
}

/// A cost line: stored once its resource is released, else estimated up to now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CostLine {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_run_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spawn_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_resource_id: Option<Uuid>,
    /// `resource`, or `root_volume` for a volume billed with its server.
    pub component: String,
    pub kind: PriceKind,
    pub service_category: ServiceCategory,
    pub provider: Provider,
    pub location: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    pub start: DateTime,
    pub end: DateTime,
    pub billed_seconds: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    pub consumed_unit: ConsumedUnit,
    /// Per `price_unit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_unit: Option<PriceUnit>,
    /// None: unpriced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_cost: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_cost: Option<Money>,
    /// The provider doesn't state the rounding applied, or the rule was picked after the fact.
    pub rounding_assumed: bool,
    /// Its spawn's release was closed by hand: the line ends at the close.
    pub released_by_hand: bool,
    /// Not released yet: estimated up to now, not stored.
    pub estimated: bool,
}

/// What lines add up to in one currency. Currencies are never added together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CostTotal {
    /// Serialized flat: `amount` and `currency` next to `includes_estimate`.
    #[serde(flatten)]
    pub total: Money,
    /// Some of it is an estimate of resources still running.
    pub includes_estimate: bool,
}

/// What a run consumed and cost: its machine, what it asked for against what it got, its
/// phases, spawns and attempts, and its cost lines. Never public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunConsumption {
    pub run_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<super::RunProgram>,
    /// Where it ran: a cluster run, a local run or one not spawned yet has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<ConsumptionMachine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested: Option<ConsumptionResources>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provisioned: Option<ConsumptionResources>,
    pub phases: Vec<ConsumptionPhase>,
    pub spawns: Vec<ConsumptionSpawn>,
    pub attempts: Vec<ConsumptionAttempt>,
    pub lines: Vec<CostLine>,
    /// List cost per currency.
    pub totals: Vec<CostTotal>,
    /// Effective cost per currency, once known.
    pub effective_totals: Vec<CostTotal>,
    /// Lines without a list price.
    pub unpriced_lines: u32,
    /// What caused the cost (#213).
    pub drivers: CostDrivers,
    /// What it used, per scope, once it ended and reported usage (#204).
    #[serde(default)]
    pub usage: Vec<MetricSummary>,
}

/// What the run asked for over what its machine had, per resource (1.0 = all of it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NeedShares {
    pub cpu: f64,
    pub memory: f64,
    pub storage: f64,
}

/// Offers a spawn policy rule or limit removed, as counted when deciding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RemovedOffers {
    pub by: String,
    pub count: u32,
}

/// What choosing the offer the run ran on cost over the cheapest one meeting its needs, in the
/// chosen offer's currency: the hourly gap over the server's billed time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PolicyPremium {
    pub chosen_hourly_price: f64,
    pub cheapest_hourly_price: f64,
    pub currency: CurrencyCode,
    pub amount: f64,
    /// What the spawn policy removed, when one applied.
    pub removed: Vec<RemovedOffers>,
}

/// A phase's share of the server's billed time and list cost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PhaseCost {
    pub kind: ConsumptionPhaseKind,
    /// Billed seconds of the phase.
    pub seconds: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<CurrencyCode>,
}

/// Bytes a run wrote to storage, per kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageWritten {
    pub kind: StorageWrittenKind,
    pub bytes: u64,
}

/// What caused a run's cost, from what the platform records (#213).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CostDrivers {
    /// Requested over provisioned, per resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_shares: Option<NeedShares>,
    /// The resource the run used the largest share of, the one that most likely set the
    /// machine's size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_need: Option<BindingNeed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_premium: Option<PolicyPremium>,
    /// The server's billed time split by phase, with each phase's share of its list cost.
    pub overhead: Vec<PhaseCost>,
    /// List cost of spawns the run didn't run on, per currency.
    pub failed_attempts: Vec<CostTotal>,
    pub cache_hits: u32,
    pub cache_misses: u32,
    pub storage_written: Vec<StorageWritten>,
}

/// One run of a group, its place in the group and what it cost.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct GroupRunConsumption {
    pub run_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,
    /// 0 for the root, none while an ancestor is unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<u16>,
    /// The run's own entrypoint, `path::name`, and the hash of its parameters as posted: runs
    /// with both equal did the same thing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters_sha256: Option<String>,
    pub status: super::ExecutionRunStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<super::ExecutionRunResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<ConsumptionMachine>,
    pub phases: Vec<ConsumptionPhase>,
    pub totals: Vec<CostTotal>,
    pub unpriced_lines: u32,
    pub drivers: CostDrivers,
    /// On the chain of runs that set the group's wall-clock time.
    pub critical: bool,
}

/// How a program's executions usually go: medians over the period, never across currencies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramBaseline {
    /// Ended executions counted.
    pub executions: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_duration_s: Option<i64>,
    /// Median list cost per execution, per currency.
    pub median_costs: Vec<CostTotal>,
    pub days: u32,
}

/// What an execution (a run group) consumed and cost: its runs, the chain that set its
/// wall-clock time, its totals and drivers, and how its program usually goes. Never public.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct GroupConsumption {
    pub group_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<super::RunProgram>,
    pub runs: Vec<GroupRunConsumption>,
    /// Run ids from the root to the run that ended last.
    pub critical_path: Vec<Uuid>,
    /// From the first request to the last end, none while a run lasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall_clock_s: Option<i64>,
    /// Billed seconds of every server of the group.
    pub billed_machine_s: i64,
    pub totals: Vec<CostTotal>,
    pub effective_totals: Vec<CostTotal>,
    pub unpriced_lines: u32,
    /// Drivers summed over the runs.
    pub failed_attempts: Vec<CostTotal>,
    pub policy_premiums: Vec<CostTotal>,
    pub cache_hits: u32,
    pub cache_misses: u32,
    pub storage_written: Vec<StorageWritten>,
    /// The same program, version and entrypoint over the last days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline: Option<ProgramBaseline>,
}

/// The period programs are summed over: executions whose first run was requested from `from`
/// (included) to `to` (excluded). Defaults: the last 30 days.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime>,
}

/// A program's version and the entrypoints it was launched from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramVersionSummary {
    /// None: unversioned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub entrypoints: Vec<String>,
    pub executions: u32,
    pub failed: u32,
    pub totals: Vec<CostTotal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_execution: Option<DateTime>,
}

/// A program (the package name of its root runs' entrypoint) over the period.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramSummary {
    pub name: String,
    pub versions: Vec<ProgramVersionSummary>,
    pub executions: u32,
    pub failed: u32,
    pub totals: Vec<CostTotal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_execution: Option<DateTime>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramList {
    pub from: DateTime,
    pub to: DateTime,
    pub list: Vec<ProgramSummary>,
    /// Executions whose root never said what it ran.
    pub unattributed_executions: u32,
}

/// Buckets of a time series.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum TimeBucket {
    Day,
    Week,
    Month,
}

/// One program's executions over a period, narrowed by version, entrypoint and declared source.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramConsumptionRequest {
    pub name: String,
    /// Absent: every version. Unversioned executions are asked for with `unversioned`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default)]
    pub unversioned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket: Option<TimeBucket>,
}

/// Cost per execution in one currency: median, 95th percentile, total, and what failed
/// executions cost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CostStats {
    pub currency: CurrencyCode,
    pub p50: f64,
    pub p95: f64,
    pub total: f64,
    pub failed_total: f64,
}

/// How a set of executions went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionStats {
    pub executions: u32,
    pub failed: u32,
    /// Of ended executions, from the first request to the last end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_p50_s: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_p95_s: Option<i64>,
    pub cost: Vec<CostStats>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramVersionConsumption {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub stats: ExecutionStats,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramEntrypointConsumption {
    pub entrypoint: String,
    pub stats: ExecutionStats,
}

/// Executions whose root runs got the same parameters, shown as posted.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramParameterSet {
    pub parameters_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, RawValue>>,
    pub stats: ExecutionStats,
}

/// Distributed runs with the same entrypoint and parameters, across the executions.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramChildConsumption {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters_sha256: Option<String>,
    /// As posted by one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, RawValue>>,
    pub runs: u32,
    pub failed: u32,
    /// Billed seconds of their servers, and seconds they executed.
    pub billed_seconds: i64,
    pub executed_seconds: i64,
    pub instance_types: Vec<String>,
    /// Cost per run.
    pub cost: Vec<CostStats>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramBucket {
    pub start: DateTime,
    pub executions: u32,
    pub failed: u32,
    pub totals: Vec<CostTotal>,
}

/// One program over a period: per version, entrypoint, root parameter set and distributed run,
/// a time series, and storage written per execution. Never public.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramConsumption {
    pub name: String,
    pub from: DateTime,
    pub to: DateTime,
    pub stats: ExecutionStats,
    pub versions: Vec<ProgramVersionConsumption>,
    pub entrypoints: Vec<ProgramEntrypointConsumption>,
    pub parameter_sets: Vec<ProgramParameterSet>,
    pub children: Vec<ProgramChildConsumption>,
    pub series: Vec<ProgramBucket>,
    /// Average bytes written per execution, per kind.
    pub storage_per_execution: Vec<StorageWritten>,
}

/// What organization totals are grouped by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ConsumptionDimension {
    Program,
    Entrypoint,
    Repository,
    Reference,
    Provider,
    Credential,
    Location,
    Sku,
    /// Who started the execution's root run.
    User,
    /// A tag of the execution's root run (a line counts once per tag).
    Tag,
    /// `compute`, `storage` or `network`.
    Category,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationConsumptionRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<ConsumptionDimension>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket: Option<TimeBucket>,
}

/// Lines of one value of the dimension asked for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionGroup {
    /// None: lines without that dimension (unattributed, no tag...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What to show for it, when it isn't the key (a credential's name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub totals: Vec<CostTotal>,
    pub effective_totals: Vec<CostTotal>,
    pub unpriced_lines: u32,
    pub billed_seconds: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionBucket {
    pub start: DateTime,
    pub totals: Vec<CostTotal>,
    pub effective_totals: Vec<CostTotal>,
}

/// What an organization stored on a day: `artifacts`, `caches`, `reports`, and `managed`, the
/// bytes on the platform's bucket.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageSnapshot {
    pub date: DateTime,
    pub kind: StorageSnapshotKind,
    pub bytes: u64,
    pub objects: u64,
}

/// An organization's cost over a period, from cost lines whose period started in it, grouped
/// and bucketed as asked, and its storage over the period. Never public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationConsumption {
    pub from: DateTime,
    pub to: DateTime,
    pub totals: Vec<CostTotal>,
    pub effective_totals: Vec<CostTotal>,
    pub unpriced_lines: u32,
    /// Resources still up, estimated up to now: not in `totals`.
    pub running: Vec<CostTotal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<ConsumptionDimension>,
    pub groups: Vec<ConsumptionGroup>,
    pub series: Vec<ConsumptionBucket>,
    pub storage: Vec<StorageSnapshot>,
}

/// A provider resource up now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct LiveResource {
    pub resource_id: Uuid,
    pub spawn_id: Uuid,
    pub run_id: Uuid,
    pub provider: Provider,
    pub location: String,
    pub kind: PriceKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    pub created: DateTime,
    /// Its release keeps failing (#139).
    pub stuck: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_release_error: Option<String>,
    /// Amounts: Admins, Operators and core staff only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burn_per_hour: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_so_far: Option<f64>,
    /// What it cost since its run ended, while it should have been released.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_since_run_end: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<CurrencyCode>,
}

/// An organization's provider resources up now, what they burn and what they cost so far.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct LiveConsumption {
    pub resources: Vec<LiveResource>,
    /// Per currency, empty without the right to see amounts.
    pub burn_per_hour: Vec<CostTotal>,
    pub cost_so_far: Vec<CostTotal>,
    pub stuck: u32,
}

/// A run's usage in a scope, summed when the run ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct MetricSummary {
    pub scope: String,
    pub samples: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_avg_mcpu: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_p95_mcpu: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_peak_mcpu: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_avg_mb: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_peak_mb: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_peak_mb: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_rx_total: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_tx_total: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<MetricCapacity>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunMetricsRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

/// A scope's samples, oldest first, while kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ScopeSamples {
    pub scope: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<MetricCapacity>,
    pub samples: Vec<MetricSample>,
}

/// A run's usage: raw samples per scope while kept, and summaries once it ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunMetrics {
    pub run_id: Uuid,
    pub scopes: Vec<ScopeSamples>,
    pub summaries: Vec<MetricSummary>,
}

/// Two sides of a program to compare, each `version:<v>`, `unversioned`, `entrypoint:<path::name>`,
/// `parameters:<sha256>` (a root parameter set) or `execution:<group id>`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramCompareRequest {
    pub name: String,
    pub a: String,
    pub b: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime>,
}

/// A distributed run on one side: medians over its runs there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CompareChildSide {
    pub runs: u32,
    pub failed: u32,
    /// Cost per run.
    pub cost: Vec<CostStats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executed_p50_s: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billed_p50_s: Option<i64>,
    pub instance_types: Vec<String>,
    /// The hourly price of its machines, when all had the same in one currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hourly_price: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_currency: Option<String>,
    /// What one of its runs asked for, engine and containers summed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested: Option<ConsumptionResources>,
    pub container_images: Vec<String>,
    pub cache_hits: u32,
    pub cache_misses: u32,
}

/// A difference of cost in one currency, split by cause: the machine's price
/// (`(p_b - p_a) x t_a`), the billed time (`p_b x (t_b - t_a)`), and runs only one side has.
/// The split is none when the two sides' prices are in different currencies or unknown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CostDelta {
    pub currency: String,
    pub total: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<f64>,
    pub added: f64,
    pub removed: f64,
}

/// A distributed run matched across the sides by its entrypoint and parameters as posted.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CompareChild {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, RawValue>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<CompareChildSide>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<CompareChildSide>,
    /// Median per run, b against a.
    pub delta: Vec<CostDelta>,
}

/// A root parameter that differs between the sides, as posted (secrets by reference only).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ParameterChange {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<RawValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<RawValue>,
}

/// Two sides of a program compared: their statistics, their distributed runs matched by
/// entrypoint and parameters, the cost difference of each split by cause, sorted by how much it
/// contributes, and the root parameters that differ. Never public.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramComparison {
    pub name: String,
    pub from: DateTime,
    pub to: DateTime,
    pub a: ExecutionStats,
    pub b: ExecutionStats,
    pub children: Vec<CompareChild>,
    /// The children's deltas summed, per currency.
    pub totals: Vec<CostDelta>,
    pub parameter_changes: Vec<ParameterChange>,
    /// Fewer than 3 executions on a side.
    pub low_confidence: bool,
}
