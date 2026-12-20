use crate::{Arch, Gpu, ServiceMode, Source, SystemRequest, Uuid};
use core::net::IpAddr;
use melodium_share::{Identifier, RawValue};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunRequest {
    pub config: Option<ExecutionRunRequestConfig>,
    pub id: Option<Uuid>,
    pub organization_id: Option<Uuid>,
    pub edition: Option<String>,
    pub version: String,
    pub mode: ExecutionRunModeRequest,
    pub max_duration: Option<u32>,
    pub memory: Option<u32>,
    pub cpu: Option<u32>,
    pub storage: Option<u32>,
    pub arch: Option<Arch>,
    /// System the worker must run, as `"os": {...}` or `"image": "..."` in the JSON.
    #[serde(flatten)]
    #[cfg_attr(feature = "typescript", tsify(type = "{ os?: Os; image?: string }"))]
    pub system: SystemRequest,
    /// GPUs dedicated to the engine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    /// The source the run builds from, as the program declares it: only the `program` origin may
    /// be claimed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    pub volumes: Vec<ExecutionRunVolume>,
    pub containers: Vec<ExecutionRunContainerRequest>,
    pub service_containers: Vec<ExecutionRunServiceContainerRequest>,
    pub tags: Vec<String>,
    pub group_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    #[serde(default)]
    pub local_exec: bool,
    /// Token (`cad_cs_...`) of the cache scope the run's caches belong to, held only by those
    /// allowed to write them. None: the scope of the parent run, or else the organization's
    /// default one. Never forwarded to workers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_scope: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunVolumeMount {
    pub name: String,
    pub mount_point: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunModeRequest {
    Direct,
    Distribution,
    DirectProject { entrypoint: String, project: () },
    DistributionSecretKey { key: Uuid },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunContainerRequest {
    pub name: String,
    pub image: String,
    pub pull_secret: String,
    /// Name of the organization's secret holding the registry credentials, given to the machine
    /// at boot instead of `pull_secret`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_secret_name: Option<String>,
    pub memory: u32,
    pub cpu: u32,
    pub storage: u32,
    /// Architecture the container requires, none meaning the one of the machine the worker runs on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<Arch>,
    /// GPUs dedicated to the container.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    pub mounts: Vec<ExecutionRunVolumeMount>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunServiceContainerRequest {
    pub name: String,
    pub image: String,
    pub pull_secret: String,
    /// Name of the organization's secret holding the registry credentials, given to the machine
    /// at boot instead of `pull_secret`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_secret_name: Option<String>,
    pub memory: u32,
    pub cpu: u32,
    pub storage: u32,
    /// Architecture the container requires, none meaning the one of the machine the worker runs on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<Arch>,
    /// GPUs dedicated to the container.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    pub mounts: Vec<ExecutionRunVolumeMount>,
    pub env: HashMap<String, String>,
    /// Variables whose values are the organization's secrets, by variable name, given to the
    /// machine at boot. A name is never in both `env` and `secret_env`.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub secret_env: HashMap<String, String>,
    pub command: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunRequestConfig {
    pub cluster_mode_preference: Option<Vec<ServiceMode>>,
    pub cluster_mode_requirement: Option<Vec<ServiceMode>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunDistributionAccess {
    pub id: Uuid,
    pub addresses: Vec<IpAddr>,
    pub port: u16,
    pub key: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunDistributionResponse {
    Started(Option<ExecutionRunDistributionAccess>),
    Error(Vec<String>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunResponse {
    Ok(Uuid),
    Error(Vec<String>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunVolume {
    pub name: String,
    pub storage: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunResult {
    Success(Option<Vec<String>>),
    Failure(Option<Vec<String>>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunLocalEnd {
    pub run_id: Uuid,
    pub result: ExecutionRunResult,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunLocalLaunched {
    pub run_id: Uuid,
    pub response: ExecutionRunDistributionResponse,
}

/// Reports a non-fatal issue on a still-running run (e.g. a container that died mid-run) without
/// finalizing it: unlike `ExecutionRunLocalEnd`, this never changes `status`/`end_date` and never
/// triggers provider VM termination. The run's own process remains the authority on whether it
/// ultimately succeeds or fails; this only appends to the run's error log for visibility.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunLocalWarning {
    pub run_id: Uuid,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingRequest {
    pub run_id: Uuid,
    pub group_id: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReporting {
    pub run_id: Uuid,
    pub group_id: Uuid,
    pub dashboard: Option<String>,
    pub logs: Option<ExecutionReportingPushSpecs>,
    pub debug: Option<ExecutionReportingPushSpecs>,
    pub program: Option<ExecutionReportingPushSpecs>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[non_exhaustive]
#[serde(rename_all = "snake_case")]
pub enum ExecutionReportingPushSpecs {
    PresignedPutS3 {
        uri: String,
        headers: HashMap<String, String>,
    },
    PresignedPostS3 {
        uri: String,
        fields: HashMap<String, String>,
        path: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingChunks {
    pub chunks: u128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingProgramDetails {
    pub run_id: Uuid,
    pub group_id: Uuid,
    pub entrypoint: Identifier,
    pub parameters: BTreeMap<String, RawValue>,
}
