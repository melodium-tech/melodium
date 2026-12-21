use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    pub async fn execution_cluster_token_create(
        &self,
        auth: &NewExecutionClusterAuthenticationToken,
    ) -> ApiResult<NewExecutionClusterAuthenticationTokenResponse> {
        self.core().post_auth("/cluster-tokens", auth).await
    }

    pub async fn execution_cluster_token_revoke(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/cluster-tokens/{id}"), None::<()>.as_ref())
            .await
    }

    pub async fn execution_cluster_token_list(
        &self,
        id: &Uuid,
    ) -> ApiResult<ExecutionClusterAuthenticationTokenList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/cluster-tokens"))
            .await
    }

    pub async fn execution_cluster(
        &self,
        cluster_id: &Uuid,
    ) -> ApiResult<DetailedExecutionCluster> {
        self.core()
            .get_auth(&format!("/clusters/{cluster_id}"))
            .await
    }

    pub async fn execution_cluster_list(
        &self,
        options: &ListRequest,
    ) -> ApiResult<ExecutionClusterList> {
        self.core()
            .get_auth_query(&format!("/clusters"), options)
            .await
    }

    pub async fn execution_cluster_list_organization(
        &self,
        params: &ExecutionClusterListOrganizationRequest,
    ) -> ApiResult<ExecutionClusterList> {
        self.core()
            .get_auth_query(
                &format!(
                    "/organizations/{organization_id}/clusters",
                    organization_id = params.organization_id
                ),
                &params.options,
            )
            .await
    }

    pub async fn execution_cluster_delete(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/clusters/{id}"), None::<()>.as_ref())
            .await
    }

    pub async fn provider_authentication_add(
        &self,
        request: &ProviderAuthenticationRequest,
    ) -> ApiResult<ProviderAuthentication> {
        self.core().post_auth("/provider-keys", request).await
    }

    pub async fn provider_authentication_check(
        &self,
        request: &ProviderAuthenticationRequest,
    ) -> ApiResult<ProviderPermissionReport> {
        self.core().post_auth("/provider-keys/check", request).await
    }

    pub async fn provider_authentication_list(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<ProviderAuthenticationList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/provider-keys"))
            .await
    }

    pub async fn provider_authentication_delete(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/provider-keys/{id}"), None::<()>.as_ref())
            .await
    }

    pub async fn provider_authentication_zones(
        &self,
        id: &Uuid,
        request: &ProviderAuthenticationZonesRequest,
    ) -> ApiResult<ProviderAuthentication> {
        self.core()
            .patch_auth(&format!("/provider-keys/{id}"), request)
            .await
    }

    pub async fn provider_zones(&self, request: &ProviderZonesRequest) -> ApiResult<ProviderZones> {
        self.core().get_query("/provider-zones", request).await
    }

    pub async fn provider_instance_types(
        &self,
        auth_id: &Uuid,
    ) -> ApiResult<ProviderInstanceTypeList> {
        self.core()
            .get_auth(&format!("/provider-keys/{auth_id}/instance-types"))
            .await
    }

    pub async fn provider_images(&self, auth_id: &Uuid) -> ApiResult<ProviderImageList> {
        self.core()
            .get_auth(&format!("/provider-keys/{auth_id}/images"))
            .await
    }

    pub async fn provider_instance(&self, instance_id: &Uuid) -> ApiResult<ProviderInstanceInfo> {
        self.core()
            .get_auth(&format!("/instances/{instance_id}"))
            .await
    }

    pub async fn provider_instances(&self, auth_id: &Uuid) -> ApiResult<ProviderInstanceList> {
        self.core()
            .get_auth(&format!("/provider-keys/{auth_id}/instances"))
            .await
    }

    pub async fn provider_instances_organization(
        &self,
        params: &ProviderInstanceListOrganizationRequest,
    ) -> ApiResult<ProviderInstanceList> {
        self.core()
            .get_auth_query(
                &format!(
                    "/organizations/{organization_id}/instances",
                    organization_id = params.organization_id
                ),
                &params.options,
            )
            .await
    }

    pub async fn provider_api_calls_organization(
        &self,
        params: &ProviderApiCallListOrganizationRequest,
    ) -> ApiResult<ProviderApiCallList> {
        self.core()
            .get_auth_query(
                &format!(
                    "/organizations/{organization_id}/provider-calls",
                    organization_id = params.organization_id
                ),
                &params.options,
            )
            .await
    }

    pub async fn provider_spawn_released_by_hand(
        &self,
        spawn_id: &Uuid,
        request: &ReleaseByHandRequest,
    ) -> ApiResult<ReleaseByHandResponse> {
        self.core()
            .post_auth(&format!("/spawns/{spawn_id}/released-by-hand"), request)
            .await
    }

    pub async fn provider_resources_organization(
        &self,
        params: &ProviderResourceListOrganizationRequest,
    ) -> ApiResult<ProviderResourceList> {
        self.core()
            .get_auth_query(
                &format!(
                    "/organizations/{organization_id}/provider-resources",
                    organization_id = params.organization_id
                ),
                &params.options,
            )
            .await
    }

    pub async fn spawn_policy(&self, organization_id: &Uuid) -> ApiResult<SpawnPolicyState> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/spawn-policy"))
            .await
    }

    pub async fn spawn_policy_version(
        &self,
        organization_id: &Uuid,
        number: u32,
    ) -> ApiResult<SpawnPolicyVersion> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/spawn-policy/versions/{number}"
            ))
            .await
    }

    pub async fn spawn_policy_version_create(
        &self,
        organization_id: &Uuid,
        version: &NewSpawnPolicyVersion,
    ) -> ApiResult<SpawnPolicyVersionSaved> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/spawn-policy/versions"),
                version,
            )
            .await
    }

    pub async fn spawn_policy_activate(
        &self,
        organization_id: &Uuid,
        activation: &SpawnPolicyActivation,
    ) -> ApiResult<SpawnPolicyState> {
        self.core()
            .put_auth(
                &format!("/organizations/{organization_id}/spawn-policy/active"),
                activation,
            )
            .await
    }

    pub async fn spawn_policy_test(
        &self,
        organization_id: &Uuid,
        number: u32,
        request: &SpawnPolicyTestRequest,
    ) -> ApiResult<SpawnPolicyTestResult> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/spawn-policy/versions/{number}/test"),
                request,
            )
            .await
    }

    pub async fn spawn_policy_replay(
        &self,
        organization_id: &Uuid,
        number: u32,
        request: &SpawnPolicyReplayRequest,
    ) -> ApiResult<SpawnPolicyReplay> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/spawn-policy/versions/{number}/replay"),
                request,
            )
            .await
    }

    pub async fn spawn_policy_deactivate(&self, organization_id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/spawn-policy/active"),
                None::<()>.as_ref(),
            )
            .await
    }

    pub async fn spawn_decisions(
        &self,
        organization_id: &Uuid,
        options: &SpawnDecisionListRequest,
    ) -> ApiResult<SpawnDecisionList> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/spawn-decisions"),
                options,
            )
            .await
    }

    pub async fn spawn_decision(
        &self,
        organization_id: &Uuid,
        decision_id: &Uuid,
    ) -> ApiResult<SpawnDecisionDetail> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/spawn-decisions/{decision_id}"
            ))
            .await
    }

    pub async fn image_aliases(&self, organization_id: &Uuid) -> ApiResult<ImageAliasList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/image-aliases"))
            .await
    }

    pub async fn set_image_alias(
        &self,
        organization_id: &Uuid,
        alias: &str,
        provider: &str,
        request: &ImageAliasRequest,
    ) -> ApiResult<ImageAlias> {
        self.core()
            .put_auth(
                &format!("/organizations/{organization_id}/image-aliases/{alias}/{provider}"),
                request,
            )
            .await
    }

    pub async fn remove_image_alias(
        &self,
        organization_id: &Uuid,
        alias: &str,
        provider: &str,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/image-aliases/{alias}/{provider}"),
                None::<()>.as_ref(),
            )
            .await
    }
}
