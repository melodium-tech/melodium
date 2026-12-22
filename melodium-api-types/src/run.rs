//! Starting a run, following a distributed one, and pushing its reports.

use crate::{Arch, Gpu, ServiceMode, Source, SystemRequest, Uuid};
use core::net::IpAddr;
use melodium_share::{Identifier, RawValue};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// A run to start, for `execution_run_start`: what it needs, where it belongs, and how it is
/// executed.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunRequest {
    /// Which service modes of clusters it prefers or requires, absent for none.
    pub config: Option<ExecutionRunRequestConfig>,
    /// The id the engine gave the run, only with `local_exec` (403 otherwise); absent for the API
    /// to give one.
    pub id: Option<Uuid>,
    /// The organization, with a member's session; absent with a run or machine token, whose
    /// organization it is.
    pub organization_id: Option<Uuid>,
    /// The edition of the engine the machine must run (`standard`, `container`...), absent when any
    /// suits.
    pub edition: Option<String>,
    /// The version of the engine requesting it.
    pub version: String,
    /// How it is executed.
    pub mode: ExecutionRunModeRequest,
    /// The longest it may run, in seconds, absent without a limit.
    pub max_duration: Option<u32>,
    /// Memory for the engine, in megabytes, absent for none in particular.
    pub memory: Option<u32>,
    /// CPU for the engine, in millicores (1000 is one CPU), absent for none in particular.
    pub cpu: Option<u32>,
    /// Storage for the engine, in megabytes, absent for none in particular.
    pub storage: Option<u32>,
    /// The CPU architecture the machine must have, absent when any suits.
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
    /// Volumes shared between the engine and its containers.
    pub volumes: Vec<ExecutionRunVolume>,
    /// Containers run alongside the engine as executors.
    pub containers: Vec<ExecutionRunContainerRequest>,
    /// Containers run alongside the engine as services.
    pub service_containers: Vec<ExecutionRunServiceContainerRequest>,
    /// Its tags; `public=true` makes it public.
    pub tags: Vec<String>,
    /// The group it joins, one of its organization's; absent to start a group.
    pub group_id: Option<Uuid>,
    /// The run that starts it, one of its organization's known to the API.
    pub parent_id: Option<Uuid>,
    /// Whether the engine executes it itself rather than on a machine of its own.
    #[serde(default)]
    pub local_exec: bool,
    /// Token (`cad_cs_...`) of the cache scope the run's caches belong to, held only by those
    /// allowed to write them. None: the scope of the parent run, or else the organization's
    /// default one. Never forwarded to workers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_scope: Option<String>,
}

/// Where a container mounts a volume.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunVolumeMount {
    /// The volume.
    pub name: String,
    /// The path it is mounted at in the container.
    pub mount_point: String,
}

/// How a run is executed.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunModeRequest {
    /// The engine executes the program itself.
    Direct,
    /// A machine of its own runs a worker the engine distributes to; the API makes the key.
    Distribution,
    /// The engine executes an entrypoint of a project itself.
    DirectProject {
        /// The entrypoint, `path::name`.
        entrypoint: String,
        /// The project; nothing is sent for it.
        project: (),
    },
    /// As `distribution`, with the key the engine gives (`key`) to reach the worker.
    DistributionSecretKey {
        /// The key the worker accepts.
        key: Uuid,
    },
}

/// A container to run alongside the engine as an executor.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunContainerRequest {
    /// Its name, unique in the run.
    pub name: String,
    /// Its container image.
    pub image: String,
    /// The registry credentials to pull the image, by value, if the registry needs them.
    pub pull_secret: String,
    /// Name of the organization's secret holding the registry credentials, given to the machine
    /// at boot instead of `pull_secret`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_secret_name: Option<String>,
    /// Memory, in megabytes.
    pub memory: u32,
    /// CPU, in millicores (1000 is one CPU).
    pub cpu: u32,
    /// Storage, in megabytes.
    pub storage: u32,
    /// Architecture the container requires, none meaning the one of the machine the worker runs on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<Arch>,
    /// GPUs dedicated to the container.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    /// The volumes it mounts.
    pub mounts: Vec<ExecutionRunVolumeMount>,
}

/// A container to run alongside the engine as a service.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunServiceContainerRequest {
    /// Its name, unique in the run.
    pub name: String,
    /// Its container image.
    pub image: String,
    /// The registry credentials to pull the image, by value, if the registry needs them.
    pub pull_secret: String,
    /// Name of the organization's secret holding the registry credentials, given to the machine
    /// at boot instead of `pull_secret`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_secret_name: Option<String>,
    /// Memory, in megabytes.
    pub memory: u32,
    /// CPU, in millicores (1000 is one CPU).
    pub cpu: u32,
    /// Storage, in megabytes.
    pub storage: u32,
    /// Architecture the container requires, none meaning the one of the machine the worker runs on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<Arch>,
    /// GPUs dedicated to the container.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    /// The volumes it mounts.
    pub mounts: Vec<ExecutionRunVolumeMount>,
    /// Its environment variables, by name.
    pub env: HashMap<String, String>,
    /// Variables whose values are the organization's secrets, by variable name, given to the
    /// machine at boot. A name is never in both `env` and `secret_env`.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub secret_env: HashMap<String, String>,
    /// The command it runs, its image's own when absent.
    pub command: Option<Vec<String>>,
}

/// What a run asks of the clusters that may execute it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunRequestConfig {
    /// Service modes of clusters to try first, in order, absent for none.
    pub cluster_mode_preference: Option<Vec<ServiceMode>>,
    /// Service modes a cluster must have, absent for any.
    pub cluster_mode_requirement: Option<Vec<ServiceMode>>,
}

/// How the engine reaches the worker of a distributed run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunDistributionAccess {
    /// The id of the run.
    pub id: Uuid,
    /// The addresses of the worker.
    pub addresses: Vec<IpAddr>,
    /// The port it listens on.
    pub port: u16,
    /// The key it accepts.
    pub key: Uuid,
}

/// Where a distributed run stands, as `execution_run_access` tells it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunDistributionResponse {
    /// Its worker is up, with how to reach it when known.
    Started(Option<ExecutionRunDistributionAccess>),
    /// It did not start, or has ended, with its errors.
    Error(Vec<String>),
}

/// What `execution_run_start` answers.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunResponse {
    /// The run is started, with its id.
    Ok(Uuid),
    /// It could not start, with the reasons.
    Error(Vec<String>),
}

/// A volume shared between the engine of a run and its containers.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunVolume {
    /// Its name, as containers mount it.
    pub name: String,
    /// Its size, in megabytes.
    pub storage: u32,
}

/// How a run ended, with its error messages when it gives some.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunResult {
    /// It succeeded.
    Success(Option<Vec<String>>),
    /// It failed.
    Failure(Option<Vec<String>>),
}

/// The end of a run reported by the engine itself, for `execution_run_ended`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunLocalEnd {
    /// The run.
    pub run_id: Uuid,
    /// How it ended.
    pub result: ExecutionRunResult,
}

/// The launch of a run reported by the engine itself, for `execution_run_launched`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunLocalLaunched {
    /// The run.
    pub run_id: Uuid,
    /// Where it stands.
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
    /// The run.
    pub run_id: Uuid,
    /// The issue, appended to the errors of the run.
    pub message: String,
}

/// The run whose reports the engine pushes, for `execution_report_request`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingRequest {
    /// The run.
    pub run_id: Uuid,
    /// Its group.
    pub group_id: Uuid,
}

/// Where the engine pushes the reports of a run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReporting {
    /// The run.
    pub run_id: Uuid,
    /// Its group.
    pub group_id: Uuid,
    /// The address of its dashboard, absent when there is none.
    pub dashboard: Option<String>,
    /// Where to push its logs, absent when it pushes none.
    pub logs: Option<ExecutionReportingPushSpecs>,
    /// Where to push its debug events, absent when it pushes none.
    pub debug: Option<ExecutionReportingPushSpecs>,
    /// Where to push its program dump, absent when it pushes none.
    pub program: Option<ExecutionReportingPushSpecs>,
}

/// How to push a report to storage.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[non_exhaustive]
#[serde(rename_all = "snake_case")]
pub enum ExecutionReportingPushSpecs {
    /// A presigned `PUT`.
    PresignedPutS3 {
        /// The URL, a credential to keep out of logs.
        uri: String,
        /// The headers to send with it.
        headers: HashMap<String, String>,
    },
    /// A presigned `POST` form.
    PresignedPostS3 {
        /// The URL, a credential to keep out of logs.
        uri: String,
        /// The form fields to send with it.
        fields: HashMap<String, String>,
        /// The prefix of the keys: each chunk goes under it.
        path: String,
    },
}

/// A count of chunks of logs or debug events of a run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingChunks {
    /// How many chunks.
    pub chunks: u128,
}

/// The program a run executes, for `execution_report_run_program_details`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingProgramDetails {
    /// The run; must be the one of the address.
    pub run_id: Uuid,
    /// Its group; must be the run's.
    pub group_id: Uuid,
    /// The treatment it executes.
    pub entrypoint: Identifier,
    /// Its parameters, as given, `Secret` values redacted.
    pub parameters: BTreeMap<String, RawValue>,
}
