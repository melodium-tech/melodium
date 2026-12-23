//! What runs, groups, programs and organizations consumed and cost, with their usage metrics and
//! comparisons.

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
    /// Servers and applications.
    Compute,
    /// Volumes.
    Storage,
    /// Public addresses.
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
    /// Servers or applications.
    Server,
    /// Public addresses.
    Address,
    /// Gigabytes.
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
    /// CPU.
    Cpu,
    /// Memory.
    Memory,
    /// Storage.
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
    /// Its reports: logs, debug events, program dump.
    Reports,
    /// Its artifacts.
    Artifact,
    /// Its caches.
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
    /// Artifacts.
    Artifacts,
    /// Caches.
    Caches,
    /// Run reports.
    Reports,
    /// Everything on the platform's bucket.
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
    /// An hour of the resource.
    Hour,
    /// An hour of a gigabyte of it.
    GbHour,
    /// A month of a gigabyte of it.
    GbMonth,
}

impl PriceUnit {
    /// The name of the unit, as serialized (`hour`, `gb_hour`, `gb_month`).
    pub fn as_str(&self) -> &'static str {
        match self {
            PriceUnit::Hour => "hour",
            PriceUnit::GbHour => "gb_hour",
            PriceUnit::GbMonth => "gb_month",
        }
    }

    /// The unit of a name `as_str` gives, none for any other.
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
    /// CPU, in thousandths of a CPU.
    pub cpu_mcpu: u64,
    /// Memory, in megabytes.
    pub memory_mb: u64,
    /// Storage, in megabytes.
    pub storage_mb: u64,
}

/// The machine a run ran on, as its spawn recorded it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionMachine {
    /// The spawn that created it.
    pub spawn_id: Uuid,
    /// The provider it ran at.
    pub provider: Provider,
    /// The name of the provider credentials it was spawned with.
    pub credential_name: String,
    /// The zone it ran in.
    pub zone: String,
    /// The provider's machine type.
    pub instance_type: String,
    /// Its virtual CPUs.
    pub vcpu: u32,
    /// Its memory, in megabytes.
    pub memory_mb: u64,
    /// Its storage, in megabytes.
    pub storage_mb: u64,
    /// As the provider emitted it when selected, never converted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hourly_price: Option<f64>,
    /// The currency of `hourly_price`, absent with it.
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
    /// The engine executes the program.
    Executing,
    /// From the run's end to the server's release.
    Releasing,
    /// Billed after the release: the provider's minimum and rounding.
    RoundingTail,
}

/// A phase of the life of a run, with when it began and how long it lasted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionPhase {
    /// Which phase it is.
    pub kind: ConsumptionPhaseKind,
    /// When it began.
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
    /// The id of the spawn.
    pub spawn_id: Uuid,
    /// The provider it spawned at.
    pub provider: Provider,
    /// The zone it spawned in.
    pub zone: String,
    /// When it spawned.
    pub spawn_date: DateTime,
    /// When its resources were released, absent while they are up.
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
    /// Its number among the attempts of the run, from 1.
    pub attempt: u16,
    /// How the decision ended.
    pub outcome: super::SpawnDecisionOutcome,
    /// The offer tried, as recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<super::SpawnDecisionOffer>,
    /// What the provider answered when the spawn failed, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spawn_error: Option<String>,
    /// When it was decided.
    pub date: DateTime,
}

/// A cost line: stored once its resource is released, else estimated up to now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CostLine {
    /// The run it was for, absent for a resource of no run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_run_id: Option<Uuid>,
    /// The spawn it was for, absent for a resource of no spawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spawn_id: Option<Uuid>,
    /// The provider resource it was for, absent when it has none of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_resource_id: Option<Uuid>,
    /// `resource`, or `root_volume` for a volume billed with its server.
    pub component: String,
    /// What the price is for.
    pub kind: PriceKind,
    /// What the line pays for.
    pub service_category: ServiceCategory,
    /// The provider billing it.
    pub provider: Provider,
    /// The zone or region of the resource.
    pub location: String,
    /// The provider's product reference, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// When the billed period began.
    pub start: DateTime,
    /// When it ended, or now for an estimate.
    pub end: DateTime,
    /// Seconds billed, rounding of the provider included.
    pub billed_seconds: i64,
    /// How many of `consumed_unit`, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    /// What `quantity` counts.
    pub consumed_unit: ConsumedUnit,
    /// Per `price_unit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<Money>,
    /// What `unit_price` is per, absent with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_unit: Option<PriceUnit>,
    /// None: unpriced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_cost: Option<Money>,
    /// What was actually paid, once known, absent before.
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
    /// The run.
    pub run_id: Uuid,
    /// Its group, absent for a run outside any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<Uuid>,
    /// What it executed, absent when it never said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<super::RunProgram>,
    /// Where it ran: a cluster run, a local run or one not spawned yet has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<ConsumptionMachine>,
    /// What it asked for, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested: Option<ConsumptionResources>,
    /// What its machine had, absent without a machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provisioned: Option<ConsumptionResources>,
    /// Its phases, in order.
    pub phases: Vec<ConsumptionPhase>,
    /// Its spawns, the one it ran on and earlier attempts.
    pub spawns: Vec<ConsumptionSpawn>,
    /// Its spawn attempts, in order.
    pub attempts: Vec<ConsumptionAttempt>,
    /// Its cost lines.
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
    /// Share of the CPU.
    pub cpu: f64,
    /// Share of the memory.
    pub memory: f64,
    /// Share of the storage.
    pub storage: f64,
}

/// Offers a spawn policy rule or limit removed, as counted when deciding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RemovedOffers {
    /// The rule or limit that removed them.
    pub by: String,
    /// How many it removed.
    pub count: u32,
}

/// What choosing the offer the run ran on cost over the cheapest one meeting its needs, in the
/// chosen offer's currency: the hourly gap over the server's billed time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PolicyPremium {
    /// The hourly price of the offer chosen, in units of `currency`.
    pub chosen_hourly_price: f64,
    /// The hourly price of the cheapest offer meeting the needs, in units of `currency`.
    pub cheapest_hourly_price: f64,
    /// The currency of the prices.
    pub currency: CurrencyCode,
    /// What the choice cost over the cheapest, in units of `currency`.
    pub amount: f64,
    /// What the spawn policy removed, when one applied.
    pub removed: Vec<RemovedOffers>,
}

/// A phase's share of the server's billed time and list cost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PhaseCost {
    /// The phase.
    pub kind: ConsumptionPhaseKind,
    /// Billed seconds of the phase.
    pub seconds: i64,
    /// Its share of the list cost, in units of `currency`, absent when unpriced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The currency of `amount`, absent with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<CurrencyCode>,
}

/// Bytes a run wrote to storage, per kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageWritten {
    /// What was written.
    pub kind: StorageWrittenKind,
    /// How many bytes.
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
    /// What the spawn policy's choice cost over the cheapest offer, absent when none applied or
    /// nothing is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_premium: Option<PolicyPremium>,
    /// The server's billed time split by phase, with each phase's share of its list cost.
    pub overhead: Vec<PhaseCost>,
    /// List cost of spawns the run didn't run on, per currency.
    pub failed_attempts: Vec<CostTotal>,
    /// Caches restored.
    pub cache_hits: u32,
    /// Caches asked for and missing.
    pub cache_misses: u32,
    /// Bytes written to storage, per kind.
    pub storage_written: Vec<StorageWritten>,
}

/// One run of a group, its place in the group and what it cost.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct GroupRunConsumption {
    /// The run.
    pub run_id: Uuid,
    /// The run that started it, absent for the root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,
    /// 0 for the root, none while an ancestor is unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<u16>,
    /// The run's own entrypoint, `path::name`, and the hash of its parameters as posted: runs
    /// with both equal did the same thing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    /// The SHA-256 of its parameters as posted, absent when it never said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters_sha256: Option<String>,
    /// Where it stands.
    pub status: super::ExecutionRunStatus,
    /// How it ended, absent while it lasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<super::ExecutionRunResult>,
    /// Where it ran, absent without a machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<ConsumptionMachine>,
    /// Its phases, in order.
    pub phases: Vec<ConsumptionPhase>,
    /// Its list cost per currency.
    pub totals: Vec<CostTotal>,
    /// Its cost lines without a list price.
    pub unpriced_lines: u32,
    /// What caused its cost.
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
    /// Median duration in seconds, absent without ended executions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_duration_s: Option<i64>,
    /// Median list cost per execution, per currency.
    pub median_costs: Vec<CostTotal>,
    /// Days counted back from now.
    pub days: u32,
}

/// What an execution (a run group) consumed and cost: its runs, the chain that set its
/// wall-clock time, its totals and drivers, and how its program usually goes. Never public.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct GroupConsumption {
    /// The group.
    pub group_id: Uuid,
    /// What its root run executed, absent when it never said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<super::RunProgram>,
    /// Its runs.
    pub runs: Vec<GroupRunConsumption>,
    /// Run ids from the root to the run that ended last.
    pub critical_path: Vec<Uuid>,
    /// From the first request to the last end, none while a run lasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall_clock_s: Option<i64>,
    /// Billed seconds of every server of the group.
    pub billed_machine_s: i64,
    /// Its list cost per currency.
    pub totals: Vec<CostTotal>,
    /// Its effective cost per currency, once known.
    pub effective_totals: Vec<CostTotal>,
    /// Its cost lines without a list price.
    pub unpriced_lines: u32,
    /// Drivers summed over the runs.
    pub failed_attempts: Vec<CostTotal>,
    /// What spawn policies cost over the cheapest offers, per currency.
    pub policy_premiums: Vec<CostTotal>,
    /// Caches restored.
    pub cache_hits: u32,
    /// Caches asked for and missing.
    pub cache_misses: u32,
    /// Bytes written to storage, per kind.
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
    /// Start of the period, included; 30 days before `to` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime>,
    /// End of the period, excluded; now when absent.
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
    /// The entrypoints it was launched from.
    pub entrypoints: Vec<String>,
    /// Its executions over the period.
    pub executions: u32,
    /// Those that failed.
    pub failed: u32,
    /// Their list cost per currency.
    pub totals: Vec<CostTotal>,
    /// When it last ran, absent without executions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_execution: Option<DateTime>,
}

/// A program (the package name of its root runs' entrypoint) over the period.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramSummary {
    /// The name of the program.
    pub name: String,
    /// Its versions.
    pub versions: Vec<ProgramVersionSummary>,
    /// Its executions over the period.
    pub executions: u32,
    /// Those that failed.
    pub failed: u32,
    /// Their list cost per currency.
    pub totals: Vec<CostTotal>,
    /// When it last ran, absent without executions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_execution: Option<DateTime>,
}

/// The programs an organization ran over a period (`organization_programs`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramList {
    /// Start of the period, included.
    pub from: DateTime,
    /// End of the period, excluded.
    pub to: DateTime,
    /// The programs.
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
    /// One a day.
    Day,
    /// One a week.
    Week,
    /// One a month.
    Month,
}

/// One program's executions over a period, narrowed by version, entrypoint and declared source.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramConsumptionRequest {
    /// The name of the program.
    pub name: String,
    /// Absent: every version. Unversioned executions are asked for with `unversioned`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Only the executions without a version.
    #[serde(default)]
    pub unversioned: bool,
    /// Only those launched from this entrypoint, `path::name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    /// Only those from this repository.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// Only those from this reference (branch or tag).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Start of the period, included; 30 days before `to` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime>,
    /// End of the period, excluded; now when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime>,
    /// The buckets of the time series, none when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket: Option<TimeBucket>,
}

/// Cost per execution in one currency: median, 95th percentile, total, and what failed
/// executions cost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CostStats {
    /// The currency of the amounts.
    pub currency: CurrencyCode,
    /// The median cost, in units of `currency`.
    pub p50: f64,
    /// The 95th percentile, in units of `currency`.
    pub p95: f64,
    /// The total, in units of `currency`.
    pub total: f64,
    /// What failed executions cost, in units of `currency`.
    pub failed_total: f64,
}

/// How a set of executions went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionStats {
    /// Executions counted.
    pub executions: u32,
    /// Those that failed.
    pub failed: u32,
    /// Of ended executions, from the first request to the last end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_p50_s: Option<i64>,
    /// 95th percentile of their durations, in seconds, absent without ended executions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_p95_s: Option<i64>,
    /// Their cost, per currency.
    pub cost: Vec<CostStats>,
}

/// How one version of a program went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramVersionConsumption {
    /// The version, absent for executions without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// How its executions went.
    pub stats: ExecutionStats,
}

/// How the executions launched from one entrypoint went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramEntrypointConsumption {
    /// The entrypoint, `path::name`.
    pub entrypoint: String,
    /// How its executions went.
    pub stats: ExecutionStats,
}

/// Executions whose root runs got the same parameters, shown as posted.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramParameterSet {
    /// The SHA-256 of the parameters as posted.
    pub parameters_sha256: String,
    /// The parameters as posted, absent when not kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, RawValue>>,
    /// How its executions went.
    pub stats: ExecutionStats,
}

/// Distributed runs with the same entrypoint and parameters, across the executions.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramChildConsumption {
    /// Their entrypoint, absent when they never said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    /// The SHA-256 of their parameters, absent when they never said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters_sha256: Option<String>,
    /// As posted by one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, RawValue>>,
    /// Runs counted.
    pub runs: u32,
    /// Those that failed.
    pub failed: u32,
    /// Billed seconds of their servers, and seconds they executed.
    pub billed_seconds: i64,
    /// Seconds they executed.
    pub executed_seconds: i64,
    /// The machine types they ran on.
    pub instance_types: Vec<String>,
    /// Cost per run.
    pub cost: Vec<CostStats>,
}

/// A bucket of the time series of a program.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramBucket {
    /// When the bucket begins.
    pub start: DateTime,
    /// Executions in it.
    pub executions: u32,
    /// Those that failed.
    pub failed: u32,
    /// Their list cost per currency.
    pub totals: Vec<CostTotal>,
}

/// One program over a period: per version, entrypoint, root parameter set and distributed run,
/// a time series, and storage written per execution. Never public.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramConsumption {
    /// The name of the program.
    pub name: String,
    /// Start of the period, included.
    pub from: DateTime,
    /// End of the period, excluded.
    pub to: DateTime,
    /// How all its executions went.
    pub stats: ExecutionStats,
    /// Per version.
    pub versions: Vec<ProgramVersionConsumption>,
    /// Per entrypoint.
    pub entrypoints: Vec<ProgramEntrypointConsumption>,
    /// Per root parameter set.
    pub parameter_sets: Vec<ProgramParameterSet>,
    /// Per distributed run.
    pub children: Vec<ProgramChildConsumption>,
    /// The time series, empty without `bucket`.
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
    /// The program.
    Program,
    /// The entrypoint.
    Entrypoint,
    /// The repository.
    Repository,
    /// The reference (branch or tag).
    Reference,
    /// The provider.
    Provider,
    /// The provider credentials.
    Credential,
    /// The zone or region.
    Location,
    /// The provider's product reference.
    Sku,
    /// Who started the execution's root run.
    User,
    /// A tag of the execution's root run (a line counts once per tag).
    Tag,
    /// `compute`, `storage` or `network`.
    Category,
}

/// The period and grouping of the cost of an organization, for `organization_consumption`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationConsumptionRequest {
    /// Start of the period, included; 30 days before `to` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime>,
    /// End of the period, excluded; now when absent. At most 366 days after `from`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime>,
    /// What to group the totals by, nothing when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<ConsumptionDimension>,
    /// The buckets of the time series, none when absent.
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
    /// Its list cost per currency.
    pub totals: Vec<CostTotal>,
    /// Its effective cost per currency, once known.
    pub effective_totals: Vec<CostTotal>,
    /// Its lines without a list price.
    pub unpriced_lines: u32,
    /// Seconds billed.
    pub billed_seconds: i64,
}

/// A bucket of the time series of the cost of an organization.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ConsumptionBucket {
    /// When the bucket begins.
    pub start: DateTime,
    /// Its list cost per currency.
    pub totals: Vec<CostTotal>,
    /// Its effective cost per currency, once known.
    pub effective_totals: Vec<CostTotal>,
}

/// What an organization stored on a day: `artifacts`, `caches`, `reports`, and `managed`, the
/// bytes on the platform's bucket.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageSnapshot {
    /// The day.
    pub date: DateTime,
    /// What was stored.
    pub kind: StorageSnapshotKind,
    /// How many bytes.
    pub bytes: u64,
    /// How many objects.
    pub objects: u64,
}

/// An organization's cost over a period, from cost lines whose period started in it, grouped
/// and bucketed as asked, and its storage over the period. Never public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationConsumption {
    /// Start of the period, included.
    pub from: DateTime,
    /// End of the period, excluded.
    pub to: DateTime,
    /// List cost per currency.
    pub totals: Vec<CostTotal>,
    /// Effective cost per currency, once known.
    pub effective_totals: Vec<CostTotal>,
    /// Lines without a list price.
    pub unpriced_lines: u32,
    /// Resources still up, estimated up to now: not in `totals`.
    pub running: Vec<CostTotal>,
    /// What `groups` are by, absent when none was asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<ConsumptionDimension>,
    /// The totals per value of `group_by`.
    pub groups: Vec<ConsumptionGroup>,
    /// The time series, empty without `bucket`.
    pub series: Vec<ConsumptionBucket>,
    /// What it stored, day by day.
    pub storage: Vec<StorageSnapshot>,
}

/// A provider resource up now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct LiveResource {
    /// The provider resource.
    pub resource_id: Uuid,
    /// The spawn that created it.
    pub spawn_id: Uuid,
    /// The run it was for.
    pub run_id: Uuid,
    /// The provider it is at.
    pub provider: Provider,
    /// Its zone or region.
    pub location: String,
    /// What it is.
    pub kind: PriceKind,
    /// The provider's product reference, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// When it was created.
    pub created: DateTime,
    /// Its release keeps failing (#139).
    pub stuck: bool,
    /// What the last try to release it answered, absent when none failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_release_error: Option<String>,
    /// Amounts: Admins, Operators and core staff only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burn_per_hour: Option<f64>,
    /// What it cost since it was created, absent without the right to see amounts or a price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_so_far: Option<f64>,
    /// What it cost since its run ended, while it should have been released.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_since_run_end: Option<f64>,
    /// The currency of its amounts, absent with them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<CurrencyCode>,
}

/// An organization's provider resources up now, what they burn and what they cost so far.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct LiveConsumption {
    /// The resources up.
    pub resources: Vec<LiveResource>,
    /// Per currency, empty without the right to see amounts.
    pub burn_per_hour: Vec<CostTotal>,
    /// What they cost so far, per currency, empty without the right to see amounts.
    pub cost_so_far: Vec<CostTotal>,
    /// How many have a stuck release.
    pub stuck: u32,
}

/// A run's usage in a scope, summed when the run ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct MetricSummary {
    /// The scope: `host`, `cgroup`, or a container name.
    pub scope: String,
    /// Samples summed.
    pub samples: u32,
    /// Average CPU, in thousandths of a CPU, absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_avg_mcpu: Option<u32>,
    /// 95th percentile of CPU, in thousandths of a CPU, absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_p95_mcpu: Option<u32>,
    /// Peak CPU, in thousandths of a CPU, absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_peak_mcpu: Option<u32>,
    /// Average memory, in megabytes, absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_avg_mb: Option<u32>,
    /// Peak memory, in megabytes, absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_peak_mb: Option<u32>,
    /// Peak disk used, in megabytes, absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_peak_mb: Option<u32>,
    /// Bytes received, absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_rx_total: Option<u64>,
    /// Bytes sent, absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_tx_total: Option<u64>,
    /// What the scope could give, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<MetricCapacity>,
}

/// Which samples `run_metrics` gives.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunMetricsRequest {
    /// Only this scope, every scope when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

/// A scope's samples, oldest first, while kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ScopeSamples {
    /// The scope.
    pub scope: String,
    /// What the scope could give, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<MetricCapacity>,
    /// The samples, oldest first.
    pub samples: Vec<MetricSample>,
}

/// A run's usage: raw samples per scope while kept, and summaries once it ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunMetrics {
    /// The run.
    pub run_id: Uuid,
    /// Raw samples per scope, while kept.
    pub scopes: Vec<ScopeSamples>,
    /// Summaries per scope, once the run ended.
    pub summaries: Vec<MetricSummary>,
}

/// Two sides of a program to compare, each `version:<v>`, `unversioned`, `entrypoint:<path::name>`,
/// `parameters:<sha256>` (a root parameter set) or `execution:<group id>`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProgramCompareRequest {
    /// The name of the program.
    pub name: String,
    /// The first side.
    pub a: String,
    /// The other side.
    pub b: String,
    /// Start of the period, included; 30 days before `to` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime>,
    /// End of the period, excluded; now when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime>,
}

/// A distributed run on one side: medians over its runs there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CompareChildSide {
    /// Runs counted.
    pub runs: u32,
    /// Those that failed.
    pub failed: u32,
    /// Cost per run.
    pub cost: Vec<CostStats>,
    /// Median seconds executed, absent without ended runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executed_p50_s: Option<i64>,
    /// Median seconds billed, absent without billed runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billed_p50_s: Option<i64>,
    /// The machine types they ran on.
    pub instance_types: Vec<String>,
    /// The hourly price of its machines, when all had the same in one currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hourly_price: Option<f64>,
    /// The currency of `hourly_price`, absent with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_currency: Option<String>,
    /// What one of its runs asked for, engine and containers summed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested: Option<ConsumptionResources>,
    /// The container images they used.
    pub container_images: Vec<String>,
    /// Caches restored.
    pub cache_hits: u32,
    /// Caches asked for and missing.
    pub cache_misses: u32,
}

/// A difference of cost in one currency, split by cause: the machine's price
/// (`(p_b - p_a) x t_a`), the billed time (`p_b x (t_b - t_a)`), and runs only one side has.
/// The split is none when the two sides' prices are in different currencies or unknown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CostDelta {
    /// The currency, as an ISO 4217 code.
    pub currency: String,
    /// The whole difference, b against a, in units of `currency`.
    pub total: f64,
    /// The part due to the price of the machine, absent when the split cannot be made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<f64>,
    /// The part due to the billed time, absent when the split cannot be made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<f64>,
    /// What runs only b has add.
    pub added: f64,
    /// What runs only a has take away.
    pub removed: f64,
}

/// A distributed run matched across the sides by its entrypoint and parameters as posted.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CompareChild {
    /// Their entrypoint, absent when they never said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    /// The SHA-256 of their parameters, absent when they never said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters_sha256: Option<String>,
    /// Their parameters as posted, absent when not kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, RawValue>>,
    /// On side a, absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<CompareChildSide>,
    /// On side b, absent when it has none.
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
    /// The name of the parameter.
    pub name: String,
    /// Its value on side a, absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<RawValue>,
    /// Its value on side b, absent when it has none.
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
    /// The name of the program.
    pub name: String,
    /// Start of the period, included.
    pub from: DateTime,
    /// End of the period, excluded.
    pub to: DateTime,
    /// How side a went.
    pub a: ExecutionStats,
    /// How side b went.
    pub b: ExecutionStats,
    /// Its distributed runs, sorted by how much they contribute.
    pub children: Vec<CompareChild>,
    /// The children's deltas summed, per currency.
    pub totals: Vec<CostDelta>,
    /// The root parameters that differ.
    pub parameter_changes: Vec<ParameterChange>,
    /// Fewer than 3 executions on a side.
    pub low_confidence: bool,
}
