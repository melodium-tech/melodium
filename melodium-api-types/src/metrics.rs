use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// One usage sample of a run's scope, as the engine measured it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct MetricSample {
    pub date: DateTime,
    /// CPU used over the interval since the previous sample, in mCPU.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_mcpu: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_mb: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_used_mb: Option<u32>,
    /// Bytes received and sent since the previous sample.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_rx_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_tx_bytes: Option<u64>,
}

/// What the scope's machine or cgroup can give, as the engine sees it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct MetricCapacity {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcpu: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_mb: Option<u32>,
}

/// A batch of samples a run posts (`POST /execution/report/run/{run_id}/metrics`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunMetricsReport {
    pub run_id: Uuid,
    pub group_id: Uuid,
    /// `host`, `cgroup`, or a container name: letters, digits, `.`, `_`, `-`, 1 to 64.
    pub scope: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<MetricCapacity>,
    pub samples: Vec<MetricSample>,
}
