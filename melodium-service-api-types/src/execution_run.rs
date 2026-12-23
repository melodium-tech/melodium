//! Runs, public runs and groups, their listings and reports, and run tokens.

use crate::{
    Arch, DateTime, ExecutionRunModeRequest, ExecutionRunResult, ExecutionRunVolume,
    ExecutionRunVolumeMount, Gpu, Os, ProviderInstanceIdentifier, Source, SystemRequest, Uuid,
};
use melodium_share::{Identifier, RawValue};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A download link to a report of a run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingDownloadUrl {
    /// The link, presigned.
    pub url: String,
}

/// Download links to chunks of logs or debug events of a run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionReportingChunksDownloadUrls {
    /// How many chunks the run has in all.
    pub chunks: u128,
    /// The links, one per chunk asked for, in order.
    pub urls: Vec<String>,
}

/// The errors a run reported, empty when it reported none.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunErrorsResponse {
    /// The messages, in the order they came.
    pub errors: Vec<String>,
}

/// A page of runs or groups, the latest requested first.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunListRequest {
    /// How many to skip, none when absent.
    pub offset: Option<u32>,
    /// How many to give at most, 100 when absent.
    pub limit: Option<u32>,
    /// Only those requested at or before this date; now when absent.
    pub before: Option<DateTime>,
    /// Those not finished first, then the latest requested.
    #[serde(default)]
    pub unfinished_first: bool,
}

/// How a finished run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    /// It passed.
    Passed,
    /// It failed.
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
    /// Only runs in this status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<ExecutionRunStatus>,
    /// Only runs that ended this way.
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

/// The runs or groups of an organization to list, with the page.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunListOrganizationRequest {
    /// The organization.
    pub organization_id: Uuid,
    /// The page.
    pub options: ExecutionRunListRequest,
}

/// Runs, the latest requested first.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunList {
    /// The runs.
    pub list: Vec<ExecutionRun>,
}

/// A group of runs: the runs a distributed program started together.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunGroup {
    /// The id of the group.
    pub group_id: Uuid,
    /// When its first run started.
    pub earliest_start: DateTime,
    /// When its last run ended, absent while one lasts.
    pub last_end: Option<DateTime>,
    /// Its runs.
    pub list: Vec<ExecutionRun>,
}

/// Groups of runs, newest first.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunGroupList {
    /// The groups.
    pub list: Vec<ExecutionRunGroup>,
}

/// A run: one execution of a Mélodium program, reported by its engine or on a machine of its own.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRun {
    /// The id of the run.
    pub id: Uuid,
    /// The organization it belongs to.
    pub organization_id: Uuid,
    /// The user who started it, absent when no user did, as with some tokens.
    pub user_id: Option<Uuid>,
    /// When it was requested.
    pub request_date: DateTime,
    /// When it started, absent until then.
    pub start_date: Option<DateTime>,
    /// When it ended, absent while it lasts.
    pub end_date: Option<DateTime>,
    /// The longest it may run, in seconds, absent without a limit.
    pub duration_limit: Option<u32>,
    /// Where it stands.
    pub status: ExecutionRunStatus,
    /// How it ended, absent until it did.
    pub result: Option<ExecutionRunResult>,
    /// The cluster that executed it, absent when none did.
    pub cluster_id: Option<Uuid>,
    /// The machine spawned for it on a provider, absent when none was.
    pub instance_id: Option<ProviderInstanceIdentifier>,
    /// The group of runs it belongs to, absent for a run outside any.
    pub group_id: Option<Uuid>,
    /// The run that started it, absent for a root run.
    pub parent_id: Option<Uuid>,
    /// Its tags, as requested.
    pub tags: Vec<String>,
    /// The edition of the engine it asked for, absent when any suits.
    pub edition: Option<String>,
    /// The version of the engine that requested it.
    pub version: String,
    /// How it is executed: reported by the engine itself or distributed.
    pub mode: ExecutionRunModeRequest,
    /// Memory asked for the engine, in megabytes, absent when none was asked.
    pub memory: Option<u32>,
    /// CPU asked for the engine, in millicores (1000 is one CPU), absent when none was asked.
    pub cpu: Option<u32>,
    /// Storage asked for the engine, in megabytes, absent when none was asked.
    pub storage: Option<u32>,
    /// The CPU architecture asked for, absent when any suits.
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
    /// The volumes shared between the engine and containers.
    pub volumes: Vec<ExecutionRunVolume>,
    /// The containers run alongside the engine as executors.
    pub containers: Vec<ExecutionRunContainer>,
    /// The containers run alongside the engine as services.
    pub service_containers: Vec<ExecutionRunContainer>,
    /// The treatment it executes, absent until the engine reported it.
    pub entrypoint: Option<Identifier>,
    /// The parameters of the entrypoint as posted, absent until reported.
    pub parameters: Option<BTreeMap<String, RawValue>>,
    /// Whether the engine executes it itself, rather than on a machine of its own.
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
    /// The source.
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
    /// The id of the run.
    pub id: Uuid,
    /// The organization it belongs to.
    pub organization_id: Uuid,
    /// The display name of its organization.
    pub organization_display_name: String,
    /// When it was requested.
    pub request_date: DateTime,
    /// When it started, absent until then.
    pub start_date: Option<DateTime>,
    /// When it ended, absent while it lasts.
    pub end_date: Option<DateTime>,
    /// The longest it may run, in seconds, absent without a limit.
    pub duration_limit: Option<u32>,
    /// Where it stands.
    pub status: ExecutionRunStatus,
    /// How it ended, absent until it did.
    pub result: Option<ExecutionRunResult>,
    /// The group of runs it belongs to, absent for a run outside any.
    pub group_id: Option<Uuid>,
    /// The run that started it, absent for a root run.
    pub parent_id: Option<Uuid>,
    /// Its tags, as requested.
    pub tags: Vec<String>,
    /// The edition of the engine it asked for, absent when any suits.
    pub edition: Option<String>,
    /// The version of the engine that requested it.
    pub version: String,
    /// How it is executed: reported by the engine itself or distributed.
    pub mode: ExecutionRunModeRequest,
    /// Memory asked for the engine, in megabytes, absent when none was asked.
    pub memory: Option<u32>,
    /// CPU asked for the engine, in millicores (1000 is one CPU), absent when none was asked.
    pub cpu: Option<u32>,
    /// Storage asked for the engine, in megabytes, absent when none was asked.
    pub storage: Option<u32>,
    /// The CPU architecture asked for, absent when any suits.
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
    /// The volumes shared between the engine and containers.
    pub volumes: Vec<ExecutionRunVolume>,
    /// The containers run alongside the engine as executors.
    pub containers: Vec<ExecutionRunContainer>,
    /// The containers run alongside the engine as services.
    pub service_containers: Vec<ExecutionRunContainer>,
    /// The treatment it executes, absent until the engine reported it.
    pub entrypoint: Option<Identifier>,
    /// The parameters of the entrypoint as posted, absent until reported.
    pub parameters: Option<BTreeMap<String, RawValue>>,
    /// Whether the engine executes it itself, rather than on a machine of its own.
    pub local_exec: bool,
    /// The source it builds from, absent when nobody said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<RunSource>,
}

impl PublicExecutionRun {
    /// The public face of a run, given the display name of its organization.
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

/// Public runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PublicExecutionRunList {
    /// The runs.
    pub list: Vec<PublicExecutionRun>,
}

/// A group of runs with only its public runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PublicExecutionRunGroup {
    /// The id of the group.
    pub group_id: Uuid,
    /// When its first run started.
    pub earliest_start: DateTime,
    /// When its last run ended, absent while one lasts.
    pub last_end: Option<DateTime>,
    /// Its public runs.
    pub list: Vec<PublicExecutionRun>,
}

/// Groups holding public runs, newest first.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PublicExecutionRunGroupList {
    /// The groups.
    pub list: Vec<PublicExecutionRunGroup>,
}

/// A container run alongside the engine of a run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunContainer {
    /// Its name.
    pub name: String,
    /// Its container image.
    pub image: String,
    /// Memory asked for it, in megabytes.
    pub memory: u32,
    /// CPU asked for it, in millicores.
    pub cpu: u32,
    /// Storage asked for it, in megabytes.
    pub storage: u32,
    /// Architecture the container requires, none meaning the one of the machine the worker runs on.
    pub arch: Option<Arch>,
    /// GPUs dedicated to the container, as declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Gpu>,
    /// The volumes it mounts.
    pub mounts: Vec<ExecutionRunVolumeMount>,
}

/// The machine a run got: the image it booted, its operating system and architecture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunMachine {
    /// The provider's reference of the image (a Scaleway label or image id, an AWS AMI id...).
    pub image: Option<String>,
    /// Its operating system, absent when unknown.
    pub os: Option<Os>,
    /// Its CPU architecture, absent when unknown.
    pub arch: Option<Arch>,
}

/// A run token, without its value (`execution_run_token_list`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunAuthenticationToken {
    /// The id of the token.
    pub id: Uuid,
    /// The organization it starts runs for.
    pub organization_id: Uuid,
    /// The member who created it, in whose name it acts.
    pub user_id: Uuid,
    /// When it was created.
    pub setup_date: DateTime,
    /// When it was revoked, absent while it is not.
    pub end_date: Option<DateTime>,
    /// When it stops working.
    pub expire_date: DateTime,
    /// Its name.
    pub name: String,
    /// Its description, absent when it has none.
    pub description: Option<String>,
    /// Its prefix and last 4 characters, e.g. `cad_r_...k3Pz`, to recognize it.
    #[serde(default)]
    pub token_hint: String,
}

/// Run tokens of an organization.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionRunAuthenticationTokenList {
    /// The tokens.
    pub list: Vec<ExecutionRunAuthenticationToken>,
}

/// A run token to create, for `execution_run_token_create`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewExecutionRunAuthenticationToken {
    /// The organization it starts runs for.
    pub organization_id: Uuid,
    /// When it stops working.
    pub expire_date: DateTime,
    /// Its name.
    pub name: String,
    /// Its description, if any.
    pub description: Option<String>,
}

/// A run token just created, with its value.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewExecutionRunAuthenticationTokenResponse {
    /// The token, as listings give it.
    pub detail: ExecutionRunAuthenticationToken,
    /// Its value, given this once.
    pub token: String,
}

/// Where a run stands. `unschedulable` and `finished` are final.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunStatus {
    /// Waiting for its machine.
    Scheduling,
    /// It could not get a machine: its errors say why.
    Unschedulable,
    /// Running.
    Running,
    /// Ended; `result` says how.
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
