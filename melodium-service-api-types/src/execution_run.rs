use crate::{
    Arch, DateTime, ExecutionRunModeRequest, ExecutionRunResult, ExecutionRunVolume,
    ExecutionRunVolumeMount, Gpu, Os, ProviderInstanceIdentifier, Source, SystemRequest, Uuid,
};
use melodium_share::{Identifier, RawValue};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingDownloadUrl {
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingChunksDownloadUrls {
    pub chunks: u128,
    pub urls: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunErrorsResponse {
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunListRequest {
    pub offset: Option<u32>,
    pub limit: Option<u32>,
    pub before: Option<DateTime>,
    #[serde(default)]
    pub unfinished_first: bool,
}

/// How a finished run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    Passed,
    Failed,
}

/// What the run list of an organization is narrowed to. Each given filter must match.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunFilters {
    /// The package of the program of the run's group, as its root run reported it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// The run's own entrypoint, `path::name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    /// The parameter set of the root run of the run's group, as `program consumption` gives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<ExecutionRunStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<RunOutcome>,
    /// The repository of the run's source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// The branch or tag of the run's source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// The architecture of the machine the run got, else the one it asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<Arch>,
    /// Requested from this date included. The list's `before` closes the range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<DateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunListOrganizationRequest {
    pub organization_id: Uuid,
    pub options: ExecutionRunListRequest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunList {
    pub list: Vec<ExecutionRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunGroup {
    pub group_id: Uuid,
    pub earliest_start: DateTime,
    pub last_end: Option<DateTime>,
    pub list: Vec<ExecutionRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunGroupList {
    pub list: Vec<ExecutionRunGroup>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRun {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub user_id: Option<Uuid>,
    pub request_date: DateTime,
    pub start_date: Option<DateTime>,
    pub end_date: Option<DateTime>,
    pub duration_limit: Option<u32>,
    pub status: ExecutionRunStatus,
    pub result: Option<ExecutionRunResult>,
    pub cluster_id: Option<Uuid>,
    pub instance_id: Option<ProviderInstanceIdentifier>,
    pub group_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub tags: Vec<String>,
    pub edition: Option<String>,
    pub version: String,
    pub mode: ExecutionRunModeRequest,
    pub memory: Option<u32>,
    pub cpu: Option<u32>,
    pub storage: Option<u32>,
    pub arch: Option<Arch>,
    /// System the worker had to run, as `"os": {...}` or `"image": "..."`, as declared.
    #[serde(flatten)]
    #[cfg_attr(feature = "typescript", tsify(type = "{ os?: Os; image?: string }"))]
    pub system: SystemRequest,
    /// GPUs dedicated to the engine, as declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    /// The machine the run got, once spawned on a provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<RunMachine>,
    /// The provider's type of the last machine spawned for the run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance_type: Option<String>,
    pub volumes: Vec<ExecutionRunVolume>,
    pub containers: Vec<ExecutionRunContainer>,
    pub service_containers: Vec<ExecutionRunContainer>,
    pub entrypoint: Option<Identifier>,
    pub parameters: Option<BTreeMap<String, RawValue>>,
    #[serde(default)]
    pub local_exec: bool,
    /// Readable by anyone without an account, through the `/public/*` endpoints.
    #[serde(default)]
    pub public: bool,
    /// True once the run has read at least one secret (through `api:` or for its containers).
    #[serde(default)]
    pub used_secrets: bool,
    /// The source the run builds from, none when nobody said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<RunSource>,
    /// The program of the run's group, as its root run reported it, once it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<RunProgram>,
}

/// The program of a run group, read from its root run's entrypoint and nothing else.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunProgram {
    /// The entrypoint's package, `path[0]`.
    pub name: String,
    /// The entrypoint's version, as reported; none when it had none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// `path::name`, without the version.
    pub entrypoint: String,
}

/// The source of a run, who said so, and what its program claimed when it differs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunSource {
    #[serde(flatten)]
    pub source: Source,
    /// The root run it was inherited from, none when it's the run's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited_from: Option<Uuid>,
    /// What the run's program declared, when it differs: kept, never in place of the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed: Option<Source>,
}

/// A public run as anyone can read it, without an account (see `ExecutionRun::public`). Leaves
/// out who started it (`user_id`), and the cluster and provider instance it ran on. Parameters
/// are kept: public runs need Mélodium 0.11 or later, which redacts `Secret` values from them.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PublicExecutionRun {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub organization_display_name: String,
    pub request_date: DateTime,
    pub start_date: Option<DateTime>,
    pub end_date: Option<DateTime>,
    pub duration_limit: Option<u32>,
    pub status: ExecutionRunStatus,
    pub result: Option<ExecutionRunResult>,
    pub group_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub tags: Vec<String>,
    pub edition: Option<String>,
    pub version: String,
    pub mode: ExecutionRunModeRequest,
    pub memory: Option<u32>,
    pub cpu: Option<u32>,
    pub storage: Option<u32>,
    pub arch: Option<Arch>,
    /// System the worker had to run, as `"os": {...}` or `"image": "..."`, as declared.
    #[serde(flatten)]
    #[cfg_attr(feature = "typescript", tsify(type = "{ os?: Os; image?: string }"))]
    pub system: SystemRequest,
    /// GPUs dedicated to the engine, as declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    /// The machine the run got, once spawned on a provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<RunMachine>,
    pub volumes: Vec<ExecutionRunVolume>,
    pub containers: Vec<ExecutionRunContainer>,
    pub service_containers: Vec<ExecutionRunContainer>,
    pub entrypoint: Option<Identifier>,
    pub parameters: Option<BTreeMap<String, RawValue>>,
    pub local_exec: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<RunSource>,
}

impl PublicExecutionRun {
    pub fn from_run(run: ExecutionRun, organization_display_name: String) -> Self {
        Self {
            id: run.id,
            organization_id: run.organization_id,
            organization_display_name,
            request_date: run.request_date,
            start_date: run.start_date,
            end_date: run.end_date,
            duration_limit: run.duration_limit,
            status: run.status,
            result: run.result,
            group_id: run.group_id,
            parent_id: run.parent_id,
            tags: run.tags,
            edition: run.edition,
            version: run.version,
            mode: run.mode,
            memory: run.memory,
            cpu: run.cpu,
            storage: run.storage,
            arch: run.arch,
            system: run.system,
            gpu: run.gpu,
            machine: run.machine,
            volumes: run.volumes,
            containers: run.containers,
            service_containers: run.service_containers,
            entrypoint: run.entrypoint,
            parameters: run.parameters,
            local_exec: run.local_exec,
            source: run.source,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PublicExecutionRunList {
    pub list: Vec<PublicExecutionRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PublicExecutionRunGroup {
    pub group_id: Uuid,
    pub earliest_start: DateTime,
    pub last_end: Option<DateTime>,
    pub list: Vec<PublicExecutionRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PublicExecutionRunGroupList {
    pub list: Vec<PublicExecutionRunGroup>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunContainer {
    pub name: String,
    pub image: String,
    pub memory: u32,
    pub cpu: u32,
    pub storage: u32,
    /// Architecture the container requires, none meaning the one of the machine the worker runs on.
    pub arch: Option<Arch>,
    /// GPUs dedicated to the container, as declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    pub mounts: Vec<ExecutionRunVolumeMount>,
}

/// The machine a run got: the image it booted, its operating system and architecture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunMachine {
    /// The provider's reference of the image (a Scaleway label or image id, an AWS AMI id...).
    pub image: Option<String>,
    pub os: Option<Os>,
    pub arch: Option<Arch>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunAuthenticationToken {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub user_id: Uuid,
    pub setup_date: DateTime,
    pub end_date: Option<DateTime>,
    pub expire_date: DateTime,
    pub name: String,
    pub description: Option<String>,
    /// Its prefix and last 4 characters, e.g. `cad_r_...k3Pz`, to recognize it.
    #[serde(default)]
    pub token_hint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunAuthenticationTokenList {
    pub list: Vec<ExecutionRunAuthenticationToken>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewExecutionRunAuthenticationToken {
    pub organization_id: Uuid,
    pub expire_date: DateTime,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewExecutionRunAuthenticationTokenResponse {
    pub detail: ExecutionRunAuthenticationToken,
    pub token: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunStatus {
    Scheduling,
    Unschedulable,
    Running,
    Finished,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_json() -> serde_json::Value {
        serde_json::json!({
            "id": "00000000-0000-0000-0000-000000000001",
            "organization_id": "00000000-0000-0000-0000-000000000002",
            "user_id": null,
            "request_date": "2026-11-04T10:00:00Z",
            "start_date": null,
            "end_date": null,
            "duration_limit": null,
            "status": "scheduling",
            "result": null,
            "cluster_id": null,
            "instance_id": null,
            "group_id": null,
            "parent_id": null,
            "tags": [],
            "edition": null,
            "version": "0.11.0",
            "mode": "direct",
            "memory": null,
            "cpu": null,
            "storage": null,
            "arch": null,
            "volumes": [],
            "containers": [],
            "service_containers": [],
            "entrypoint": null,
            "parameters": null,
        })
    }

    #[test]
    fn a_run_without_used_secrets_reads_as_not_having_used_any() {
        let run: ExecutionRun = serde_json::from_value(run_json()).unwrap();
        assert!(!run.used_secrets);
        assert!(!run.local_exec);
        assert!(!run.public);
    }

    #[test]
    fn used_secrets_is_carried_by_the_run() {
        let mut json = run_json();
        json["used_secrets"] = serde_json::json!(true);
        let run: ExecutionRun = serde_json::from_value(json).unwrap();
        assert!(run.used_secrets);
        assert_eq!(serde_json::to_value(&run).unwrap()["used_secrets"], true);
    }

    #[test]
    fn public_runs_do_not_carry_used_secrets() {
        let run: ExecutionRun = serde_json::from_value(run_json()).unwrap();
        let public = PublicExecutionRun::from_run(run, "Org".to_string());
        assert!(serde_json::to_value(&public)
            .unwrap()
            .get("used_secrets")
            .is_none());
    }
}
