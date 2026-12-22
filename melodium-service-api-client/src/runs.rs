use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    pub async fn execution_run_token_create(
        &self,
        token: &NewExecutionRunAuthenticationToken,
    ) -> ApiResult<NewExecutionRunAuthenticationTokenResponse> {
        self.core().post_auth("/run-tokens", token).await
    }

    pub async fn execution_run_token_revoke(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/run-tokens/{id}"), None::<()>.as_ref())
            .await
    }

    pub async fn execution_run_token_list(
        &self,
        id: &Uuid,
    ) -> ApiResult<ExecutionRunAuthenticationTokenList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/run-tokens"))
            .await
    }

    pub async fn execution_group_runs(&self, group_id: &Uuid) -> ApiResult<ExecutionRunList> {
        self.core()
            .get_auth(&format!("/groups/{group_id}/runs"))
            .await
    }

    pub async fn execution_group_instances(
        &self,
        group_id: &Uuid,
    ) -> ApiResult<ProviderInstanceList> {
        self.core()
            .get_auth(&format!("/groups/{group_id}/instances"))
            .await
    }

    pub async fn execution_group_list(
        &self,
        options: &ExecutionRunListRequest,
    ) -> ApiResult<ExecutionRunGroupList> {
        self.core().get_auth_query("/groups", options).await
    }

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

    pub async fn execution_run(&self, run_id: &Uuid) -> ApiResult<ExecutionRun> {
        self.core().get_auth(&format!("/runs/{run_id}")).await
    }

    pub async fn execution_run_errors(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionRunErrorsResponse> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/errors"))
            .await
    }

    pub async fn execution_run_list(
        &self,
        options: &ExecutionRunListRequest,
    ) -> ApiResult<ExecutionRunList> {
        self.core().get_auth_query(&format!("/runs"), options).await
    }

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

    pub async fn execution_run_last_passed(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<Option<ExecutionRun>> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/last-passed"))
            .await
    }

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

    pub async fn execution_report_run_logs_chunks(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingChunks> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/logs/chunks"))
            .await
    }

    pub async fn execution_report_run_debug_chunks(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingChunks> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/debug/chunks"))
            .await
    }

    pub async fn execution_report_run_logs(
        &self,
        run_id: &Uuid,
        options: &ListRequest,
    ) -> ApiResult<ExecutionReportingChunksDownloadUrls> {
        self.core()
            .get_auth_query(&format!("/runs/{run_id}/logs"), options)
            .await
    }

    pub async fn execution_report_run_debug(
        &self,
        run_id: &Uuid,
        options: &ListRequest,
    ) -> ApiResult<ExecutionReportingChunksDownloadUrls> {
        self.core()
            .get_auth_query(&format!("/runs/{run_id}/debug"), options)
            .await
    }

    pub async fn execution_report_run_program_dump(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingDownloadUrl> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/program-dump"))
            .await
    }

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

    pub async fn run_render_grant(&self, run_id: &Uuid) -> ApiResult<RenderGrant> {
        self.core()
            .post_auth(&format!("/runs/{run_id}/render-grants"), &())
            .await
    }

    pub async fn run_artifacts(&self, run_id: &Uuid) -> ApiResult<ArtifactList> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/artifacts"))
            .await
    }

    pub async fn group_artifacts(&self, group_id: &Uuid) -> ApiResult<ArtifactList> {
        self.core()
            .get_auth(&format!("/groups/{group_id}/artifacts"))
            .await
    }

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

    pub async fn artifact_lock(&self, run_id: &Uuid, artifact_id: &Uuid) -> ApiResult<Artifact> {
        self.core()
            .post_auth(&format!("/runs/{run_id}/artifacts/{artifact_id}/lock"), &())
            .await
    }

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

    pub async fn artifact_events(
        &self,
        run_id: &Uuid,
        artifact_id: &Uuid,
    ) -> ApiResult<ArtifactEventList> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/artifacts/{artifact_id}/events"))
            .await
    }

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

    pub async fn artifact_provenance(&self, run_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_optional_auth_text(&format!("/artifacts/{run_id}/provenance"))
            .await
    }
}
