//! Runs and groups of runs: finding and reading them, their logs, debug events and program dumps,
//! the errors they reported, the artifacts they pushed and their provenance, render grants for
//! their reports, and the run tokens that start runs for an organization.

use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    /// Creates a run token, with which CI pipelines and programs start runs for an organization.
    ///
    /// Any member of the organization, Lambda members included (403 otherwise), after a recent
    /// [`Api::auth_mfa_verify`] when they have a second factor (428 until then). The token acts in
    /// the name of its creator, until `expire_date` or until revoked, and stops when the creator
    /// leaves the organization. It is in the answer only: the API keeps no way to read it again.
    /// The creation is recorded in the audit events.
    pub async fn execution_run_token_create(
        &self,
        token: &NewExecutionRunAuthenticationToken,
    ) -> ApiResult<NewExecutionRunAuthenticationTokenResponse> {
        self.core().post_auth("/run-tokens", token).await
    }

    /// Revokes a run token, which stops working at once.
    ///
    /// Its creator, Admins and Operators of its organization, and core staff (403 otherwise). The
    /// revocation cannot be undone and is recorded in the audit events.
    pub async fn execution_run_token_revoke(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/run-tokens/{id}"), None::<()>.as_ref())
            .await
    }

    /// Lists the run tokens of an organization, without their values.
    ///
    /// Admins and Operators of the organization get every token, Lambda members their own, core
    /// staff every token (403 otherwise).
    pub async fn execution_run_token_list(
        &self,
        id: &Uuid,
    ) -> ApiResult<ExecutionRunAuthenticationTokenList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/run-tokens"))
            .await
    }

    /// Lists the runs of a group, the runs a distributed program started together.
    ///
    /// Any member of the group's organization, and core staff. An unknown group is answered like
    /// one the caller may not read (403).
    pub async fn execution_group_runs(&self, group_id: &Uuid) -> ApiResult<ExecutionRunList> {
        self.core()
            .get_auth(&format!("/groups/{group_id}/runs"))
            .await
    }

    /// Lists the machines spawned for the runs of a group.
    ///
    /// Any member of the group's organization, and core staff. An unknown group is answered like
    /// one the caller may not read (403).
    pub async fn execution_group_instances(
        &self,
        group_id: &Uuid,
    ) -> ApiResult<ProviderInstanceList> {
        self.core()
            .get_auth(&format!("/groups/{group_id}/instances"))
            .await
    }

    /// Lists the groups of runs of every organization, newest first, for core staff.
    ///
    /// Refused (403) to anyone else. `options` pages and orders the list as
    /// [`ExecutionRunListRequest`] says.
    pub async fn execution_group_list(
        &self,
        options: &ExecutionRunListRequest,
    ) -> ApiResult<ExecutionRunGroupList> {
        self.core().get_auth_query("/groups", options).await
    }

    /// Lists the groups of runs of an organization, newest first, each with its runs.
    ///
    /// Any member of the organization, and core staff (403 otherwise). `options` pages and orders
    /// the list as [`ExecutionRunListRequest`] says.
    pub async fn execution_group_list_organization(
        &self,
        params: &ExecutionRunListOrganizationRequest,
    ) -> ApiResult<ExecutionRunGroupList> {
        self.core()
            .get_auth_query(
                &format!(
                    "/organizations/{organization_id}/groups",
                    organization_id = params.organization_id
                ),
                &params.options,
            )
            .await
    }

    /// Gives a run, with its details and whether it used secrets.
    ///
    /// Any member of the run's organization, and core staff (403 otherwise).
    pub async fn execution_run(&self, run_id: &Uuid) -> ApiResult<ExecutionRun> {
        self.core().get_auth(&format!("/runs/{run_id}")).await
    }

    /// Gives the errors a run reported, an empty list when it reported none.
    ///
    /// Any member of the run's organization, and core staff (403 otherwise).
    pub async fn execution_run_errors(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionRunErrorsResponse> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/errors"))
            .await
    }

    /// Lists the runs of every organization, the latest requested first, for core staff.
    ///
    /// Refused (403) to anyone else. `options` pages and orders the list as
    /// [`ExecutionRunListRequest`] says.
    pub async fn execution_run_list(
        &self,
        options: &ExecutionRunListRequest,
    ) -> ApiResult<ExecutionRunList> {
        self.core().get_auth_query(&format!("/runs"), options).await
    }

    /// Lists the runs of an organization that match filters, the latest requested first.
    ///
    /// Any member of the organization, and core staff (403 otherwise). `filters` narrows the runs
    /// by program, entrypoint, parameters, status, result, repository, reference, architecture and
    /// date; an unknown architecture is refused (400). Without filters it is
    /// [`Api::execution_run_list_organization`].
    pub async fn execution_run_search_organization(
        &self,
        params: &ExecutionRunListOrganizationRequest,
        filters: &ExecutionRunFilters,
    ) -> ApiResult<ExecutionRunList> {
        #[derive(serde::Serialize)]
        struct Query<'a> {
            #[serde(flatten)]
            options: &'a ExecutionRunListRequest,
            #[serde(flatten)]
            filters: &'a ExecutionRunFilters,
        }
        self.core()
            .get_auth_query(
                &format!(
                    "/organizations/{organization_id}/runs",
                    organization_id = params.organization_id
                ),
                &Query {
                    options: &params.options,
                    filters,
                },
            )
            .await
    }

    /// Gives the latest earlier run that passed with the same entrypoint and parameters as a run.
    ///
    /// Any member of the run's organization, and core staff (403 otherwise). `None` when there is
    /// no such run, or when this run reported no program.
    pub async fn execution_run_last_passed(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<Option<ExecutionRun>> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/last-passed"))
            .await
    }

    /// Lists the runs of an organization, the latest requested first.
    ///
    /// Any member of the organization, and core staff (403 otherwise). `params.options` pages and
    /// orders the list as [`ExecutionRunListRequest`] says;
    /// [`Api::execution_run_search_organization`] filters it.
    pub async fn execution_run_list_organization(
        &self,
        params: &ExecutionRunListOrganizationRequest,
    ) -> ApiResult<ExecutionRunList> {
        self.core()
            .get_auth_query(
                &format!(
                    "/organizations/{organization_id}/runs",
                    organization_id = params.organization_id
                ),
                &params.options,
            )
            .await
    }

    /// Counts the log chunks a run reported.
    ///
    /// Any member of the run's organization, or a run token of its organization (403 otherwise).
    /// Download them with [`Api::execution_report_run_logs`].
    pub async fn execution_report_run_logs_chunks(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingChunks> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/logs/chunks"))
            .await
    }

    /// Counts the debug event chunks a run reported.
    ///
    /// Any member of the run's organization, or a run token of its organization (403 otherwise).
    /// Download them with [`Api::execution_report_run_debug`].
    pub async fn execution_report_run_debug_chunks(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingChunks> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/debug/chunks"))
            .await
    }

    /// Gives download links to log chunks of a run, at most 10 a call.
    ///
    /// Any member of the run's organization, or a run token of its organization (403 otherwise).
    /// `options.offset` is the first chunk and `options.limit` how many, 10 at most. A run outside
    /// a group has no logs here (403).
    pub async fn execution_report_run_logs(
        &self,
        run_id: &Uuid,
        options: &ListRequest,
    ) -> ApiResult<ExecutionReportingChunksDownloadUrls> {
        self.core()
            .get_auth_query(&format!("/runs/{run_id}/logs"), options)
            .await
    }

    /// Gives download links to debug event chunks of a run, at most 10 a call.
    ///
    /// Any member of the run's organization, or a run token of its organization (403 otherwise).
    /// `options.offset` is the first chunk and `options.limit` how many, 10 at most. Debug events
    /// can hold any data the program handled, secrets it revealed included. A run outside a group
    /// has no debug events here (403).
    pub async fn execution_report_run_debug(
        &self,
        run_id: &Uuid,
        options: &ListRequest,
    ) -> ApiResult<ExecutionReportingChunksDownloadUrls> {
        self.core()
            .get_auth_query(&format!("/runs/{run_id}/debug"), options)
            .await
    }

    /// Gives a download link to the program dump of a run.
    ///
    /// Any member of the run's organization, or a run token of its organization (403 otherwise).
    /// Refused (403) when the run did not keep a program dump.
    pub async fn execution_report_run_program_dump(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingDownloadUrl> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/program-dump"))
            .await
    }

    /// Lists the runs of an organization that kept a program dump, the latest requested first.
    ///
    /// Any member of the organization, and core staff (403 otherwise). `options` pages the list.
    pub async fn execution_report_run_list_program_dump_organization(
        &self,
        organization_id: &Uuid,
        options: &ExecutionRunListRequest,
    ) -> ApiResult<ExecutionRunList> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/program-dumps"),
                options,
            )
            .await
    }

    /// Grants the caller the right to view every render of a run, for an hour.
    ///
    /// Any member of the run's organization, and core staff (403 otherwise); 503 when renders are
    /// not available on this server.
    pub async fn run_render_grant(&self, run_id: &Uuid) -> ApiResult<RenderGrant> {
        self.core()
            .post_auth(&format!("/runs/{run_id}/render-grants"), &())
            .await
    }

    /// Lists the artifacts of a run that are not deleted, pending ones included.
    ///
    /// Any member of the run's organization, core staff, and artifact tokens, which see the
    /// artifacts they cover (403 otherwise).
    pub async fn run_artifacts(&self, run_id: &Uuid) -> ApiResult<ArtifactList> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/artifacts"))
            .await
    }

    /// Lists the artifacts of the runs of a group that the caller may see.
    ///
    /// Any member of the group's organization, core staff, and artifact tokens, which see the
    /// artifacts they cover (403 otherwise).
    pub async fn group_artifacts(&self, group_id: &Uuid) -> ApiResult<ArtifactList> {
        self.core()
            .get_auth(&format!("/groups/{group_id}/artifacts"))
            .await
    }

    /// Changes who may read a complete artifact, or how long it is kept.
    ///
    /// Admins and Operators of the run's organization (403 otherwise). A retention in `days` counts
    /// from now. A locked artifact may only be kept longer (403 otherwise), and an artifact that is
    /// not complete is refused (400). The change is recorded in [`Api::artifact_events`].
    pub async fn artifact_update(
        &self,
        run_id: &Uuid,
        artifact_id: &Uuid,
        update: &ArtifactUpdateRequest,
    ) -> ApiResult<Artifact> {
        self.core()
            .patch_auth(&format!("/runs/{run_id}/artifacts/{artifact_id}"), update)
            .await
    }

    /// Locks a complete artifact for good, so that it is kept until it expires.
    ///
    /// Admins of the run's organization only (403 otherwise). A locked artifact is never deleted
    /// before it expires, and its expiry can only be pushed back, even by an Admin; locking cannot
    /// be undone. An artifact that is not complete is refused (400).
    pub async fn artifact_lock(&self, run_id: &Uuid, artifact_id: &Uuid) -> ApiResult<Artifact> {
        self.core()
            .post_auth(&format!("/runs/{run_id}/artifacts/{artifact_id}/lock"), &())
            .await
    }

    /// Deletes an artifact, whose addresses answer 410 from then on.
    ///
    /// Admins of the run's organization only (403 otherwise). The deletion cannot be undone, and a
    /// locked artifact is refused (403). Its events stay readable with [`Api::artifact_events`].
    pub async fn artifact_remove(
        &self,
        run_id: &Uuid,
        artifact_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/runs/{run_id}/artifacts/{artifact_id}"),
                None::<()>.as_ref(),
            )
            .await
    }

    /// Lists the changes of an artifact, oldest first, also once it is deleted.
    ///
    /// Admins and Operators of the run's organization (403 otherwise).
    pub async fn artifact_events(
        &self,
        run_id: &Uuid,
        artifact_id: &Uuid,
    ) -> ApiResult<ArtifactEventList> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/artifacts/{artifact_id}/events"))
            .await
    }

    /// Lists the artifacts of an organization across its runs and groups, newest first.
    ///
    /// Any member of the organization, and core staff (403 otherwise). The answer counts and sizes
    /// everything the filters of `request` match. Pending artifacts are listed, deleted ones only
    /// when `state` asks for them.
    pub async fn organization_artifacts(
        &self,
        organization_id: &Uuid,
        request: &OrganizationArtifactListRequest,
    ) -> ApiResult<OrganizationArtifactList> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/artifacts"),
                request,
            )
            .await
    }

    /// Gives the signed provenance statement of a run, as written: one line of DSSE envelope JSON.
    ///
    /// Whoever may read one of the run's complete artifacts, so anyone when one of them is public;
    /// without a token the call is limited per client address. It is signed with a key of
    /// [`Api::provenance_keys`]. Refused with 404 when no artifact of the run is readable or the
    /// run has no provenance yet, and with 503 when storage is unavailable.
    pub async fn artifact_provenance(&self, run_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_optional_auth_text(&format!("/artifacts/{run_id}/provenance"))
            .await
    }
}
