//! What an organization could change to spend less.

use crate::{CompareChild, CostDelta, DateTime, Money, Provider, Uuid};
use melodium_share::RawValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a recommendation is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum RecommendationKind {
    /// Runs use far less CPU or memory than they declare: declaring less would get a cheaper
    /// type.
    RightSizing,
    /// Runs are billed more than twice the time they execute.
    RoundingWaste,
    /// Spawn attempts that never ran anything, per credential and zone.
    FailedSpawns,
    /// A release that keeps failing: its resources are still billed.
    StuckRelease,
    /// A version costs or lasts more than 20 % more per execution than the previous one.
    Regression,
    /// Runs miss their cache more than half of the time.
    CacheMisses,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// What a regression is measured on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum RegressionMeasure {
    /// Median list cost per execution, in one currency.
    Cost,
    /// Median duration per execution.
    Duration,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// What a recommendation applies to. Program fields name what the executions' root runs
/// reported (#196), as reported; credential fields name where spawns were made.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RecommendationScope {
    /// The program, absent when the recommendation is not about one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// The version a regression is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The root run's entrypoint, `path::name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    /// The entrypoint of the runs concerned (distributed ones, or the root itself).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_entrypoint: Option<String>,
    /// Of the runs concerned when `run_entrypoint` is given, else of the root runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters_sha256: Option<String>,
    /// As posted by one of them, never interpreted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, RawValue>>,
    /// The provider, absent when it is not about one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Provider>,
    /// The provider credentials, absent when it is not about some.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_id: Option<Uuid>,
    /// Their name, absent with them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_name: Option<String>,
    /// Zone or region.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// The spawn of a stuck release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spawn_id: Option<Uuid>,
    /// The run of a stuck release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
}

/// CPU and memory: mCPU and MB.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CpuMemory {
    /// CPU, in thousandths of a CPU.
    pub cpu_mcpu: u64,
    /// Memory, in megabytes.
    pub memory_mb: u64,
}

/// An instance type with its hourly list price, when it has one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PricedType {
    /// The provider's machine type.
    pub instance_type: String,
    /// Its virtual CPUs.
    pub vcpu: u32,
    /// Its memory, in megabytes.
    pub memory_mb: u64,
    /// Its hourly list price, absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hourly_price: Option<Money>,
}

/// Right-sizing: what the runs declare, use and got, and what declaring less would get.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RightSizingEvidence {
    /// Runs with a usage summary of their whole machine: their `host` scope, else their
    /// `cgroup` scope.
    pub measured_runs: u32,
    /// Engine and containers summed, as the selection matches them, for the latest run.
    pub requested: CpuMemory,
    /// The 95th percentile of the runs' CPU 95th percentiles, and the highest memory peak.
    pub used: CpuMemory,
    /// What used gives with 20 % headroom, never above what is requested.
    pub suggested: CpuMemory,
    /// The type the latest run got.
    pub current: PricedType,
    /// The type the default selection (#64) would pick for the suggested needs, on the same
    /// credentials and zone.
    pub proposed: PricedType,
    /// Median billed time of the runs' servers.
    pub billed_p50_s: u64,
    /// At the current prices, for the median billed time.
    pub saving_per_run: Money,
}

/// Rounding waste: billed time against executed time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RoundingEvidence {
    /// Runs with both a billed server and an executed time.
    pub measured_runs: u32,
    /// Seconds billed, summed over the runs.
    pub billed_seconds: u64,
    /// Seconds executed, summed over the runs.
    pub executed_seconds: u64,
    /// From the servers' creation to their release.
    pub server_seconds: u64,
    /// Billed past the servers' release: the provider's minimum and rounding.
    pub rounding_seconds: u64,
    /// Median seconds billed per run.
    pub billed_p50_s: u64,
    /// Median seconds executed per run.
    pub executed_p50_s: u64,
    /// What the rounding cost, per currency.
    pub rounding_cost: Vec<Money>,
}

/// Failed spawn attempts on one credential and zone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct FailedSpawnsEvidence {
    /// Spawns other than the one their run ran on, of ended runs.
    pub attempts: u32,
    /// Runs those attempts were for.
    pub runs: u32,
    /// What the attempts cost, per currency. Admins, Operators and core staff only.
    #[serde(default)]
    pub cost: Vec<Money>,
}

/// A spawn whose release is stuck.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StuckReleaseEvidence {
    /// Its resources still up.
    pub resources: u32,
    /// When the first of them was created.
    pub since: DateTime,
    /// What the last try to release answered, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_release_error: Option<String>,
    /// Admins, Operators and core staff only, as the amounts below.
    #[serde(default)]
    pub burn_per_hour: Vec<Money>,
    /// What its resources cost since they were created, per currency.
    #[serde(default)]
    pub cost_so_far: Vec<Money>,
    /// What they cost since the run ended, per currency.
    #[serde(default)]
    pub cost_since_run_end: Vec<Money>,
}

/// A regression: a version against the previous one, for the same entrypoint and root
/// parameter set, with what explains the difference (#214).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RegressionEvidence {
    /// The version the scope's came after: the one first seen just before it.
    pub previous_version: String,
    /// What rose more than 20 %.
    pub measures: Vec<RegressionMeasure>,
    /// Executions of the previous version counted.
    pub previous_executions: u32,
    /// Median duration of the previous version, in seconds, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_duration_p50_s: Option<u64>,
    /// Median duration of this version, in seconds, absent when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_p50_s: Option<u64>,
    /// Median cost per execution, per currency.
    pub previous_cost_p50: Vec<Money>,
    /// Median cost per execution of this version, per currency.
    pub cost_p50: Vec<Money>,
    /// The differences per currency, split as the comparison of #214 splits them.
    pub totals: Vec<CostDelta>,
    /// The distributed runs that differ the most, at most 5, largest first.
    pub children: Vec<CompareChild>,
}

/// Cache misses of runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheMissesEvidence {
    /// Runs that restored at least one cache.
    pub runs: u32,
    /// Restores asked for.
    pub restores: u32,
    /// Restores that missed.
    pub misses: u32,
    /// Runs with at least one miss.
    pub runs_missing: u32,
    /// Median seconds executed by runs with a miss, absent without such runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executed_p50_s_missing: Option<u64>,
    /// Median seconds executed by runs without a miss, absent without such runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executed_p50_s_hitting: Option<u64>,
    /// What a run with a miss lasts more than one without, when both kinds were seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_lost_per_run_s: Option<u64>,
}

/// The numbers behind a recommendation: the executions it stands on, and what its kind
/// measured, in the field named after its kind.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RecommendationEvidence {
    /// Executions (run groups) in the period it stands on: never fewer than 5, except for a
    /// stuck release, which is one spawn.
    pub executions: u32,
    /// Given for a recommendation of that kind, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_sizing: Option<RightSizingEvidence>,
    /// Given for a recommendation of that kind, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rounding_waste: Option<RoundingEvidence>,
    /// Given for a recommendation of that kind, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_spawns: Option<FailedSpawnsEvidence>,
    /// Given for a recommendation of that kind, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stuck_release: Option<StuckReleaseEvidence>,
    /// Given for a recommendation of that kind, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regression: Option<RegressionEvidence>,
    /// Given for a recommendation of that kind, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_misses: Option<CacheMissesEvidence>,
}

/// Something to change, what it applies to, why, and what it would save a month.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Recommendation {
    /// What it is about.
    pub kind: RecommendationKind,
    /// What it applies to.
    pub scope: RecommendationScope,
    /// The numbers it stands on.
    pub evidence: RecommendationEvidence,
    /// Per currency, at the pace of the period (730 hours a month). Empty when it can't be
    /// estimated, or when the amounts aren't shown to the reader.
    pub monthly_saving: Vec<Money>,
}

/// An organization's recommendations, the largest saving first, and what they add up to per
/// currency. Never public.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RecommendationList {
    /// Start of the period it looked at.
    pub from: DateTime,
    /// End of that period.
    pub to: DateTime,
    /// The recommendations, the largest saving first.
    pub recommendations: Vec<Recommendation>,
    /// What they would save a month together, per currency.
    pub monthly_saving: Vec<Money>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_and_measures_are_snake_case_names() {
        assert_eq!(
            serde_json::to_string(&RecommendationKind::RightSizing).unwrap(),
            "\"right_sizing\""
        );
        assert_eq!(
            serde_json::to_string(&RecommendationKind::CacheMisses).unwrap(),
            "\"cache_misses\""
        );
        assert_eq!(
            serde_json::to_string(&RegressionMeasure::Duration).unwrap(),
            "\"duration\""
        );
    }

    #[test]
    fn evidence_gives_only_its_kind() {
        let evidence = RecommendationEvidence {
            executions: 5,
            failed_spawns: Some(FailedSpawnsEvidence {
                attempts: 7,
                runs: 6,
                cost: Vec::new(),
            }),
            ..Default::default()
        };
        let json = serde_json::to_value(&evidence).unwrap();
        let keys: Vec<&String> = json.as_object().unwrap().keys().collect();
        assert_eq!(keys, vec!["executions", "failed_spawns"]);
    }
}
