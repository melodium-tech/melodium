use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    pub async fn secrets(&self, organization_id: &Uuid) -> ApiResult<SecretList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/secrets"))
            .await
    }

    pub async fn secret_create(
        &self,
        organization_id: &Uuid,
        secret: &NewSecretRequest,
    ) -> ApiResult<Secret> {
        self.core()
            .post_auth(&format!("/organizations/{organization_id}/secrets"), secret)
            .await
    }

    pub async fn secret_new_version(
        &self,
        organization_id: &Uuid,
        secret_id: &Uuid,
        version: &NewSecretVersionRequest,
    ) -> ApiResult<Secret> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/secrets/{secret_id}/versions"),
                version,
            )
            .await
    }

    pub async fn secret_update(
        &self,
        organization_id: &Uuid,
        secret_id: &Uuid,
        update: &SecretUpdateRequest,
    ) -> ApiResult<Secret> {
        self.core()
            .patch_auth(
                &format!("/organizations/{organization_id}/secrets/{secret_id}"),
                update,
            )
            .await
    }

    pub async fn secret_remove(
        &self,
        organization_id: &Uuid,
        secret_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/secrets/{secret_id}"),
                None::<()>.as_ref(),
            )
            .await
    }

    pub async fn secret_accesses(
        &self,
        organization_id: &Uuid,
        secret_id: &Uuid,
    ) -> ApiResult<SecretAccessList> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/secrets/{secret_id}/accesses"
            ))
            .await
    }

    pub async fn storage_backends(&self, organization_id: &Uuid) -> ApiResult<StorageBackendList> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/storage-backends"
            ))
            .await
    }

    pub async fn storage_backend_check_new(
        &self,
        organization_id: &Uuid,
        request: &NewStorageBackendRequest,
    ) -> ApiResult<StorageBackendCheck> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/storage-backends/check"),
                request,
            )
            .await
    }

    pub async fn storage_backend_register(
        &self,
        organization_id: &Uuid,
        request: &NewStorageBackendRequest,
    ) -> ApiResult<StorageBackend> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/storage-backends"),
                request,
            )
            .await
    }

    pub async fn storage_backend_check(
        &self,
        organization_id: &Uuid,
        backend_id: &Uuid,
    ) -> ApiResult<StorageBackendCheck> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/storage-backends/{backend_id}/check"),
                &(),
            )
            .await
    }

    pub async fn storage_backend_update(
        &self,
        organization_id: &Uuid,
        backend_id: &Uuid,
        update: &StorageBackendUpdateRequest,
    ) -> ApiResult<StorageBackend> {
        self.core()
            .patch_auth(
                &format!("/organizations/{organization_id}/storage-backends/{backend_id}"),
                update,
            )
            .await
    }

    pub async fn storage_backend_cors_rules(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<StorageBackendCorsRules> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/storage-backends/cors-rules"
            ))
            .await
    }

    pub async fn storage_backend_only_copies(
        &self,
        organization_id: &Uuid,
        backend_id: &Uuid,
    ) -> ApiResult<StorageBackendOnlyCopyList> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/storage-backends/{backend_id}/only-copies"
            ))
            .await
    }

    pub async fn storage_backend_remove(
        &self,
        organization_id: &Uuid,
        backend_id: &Uuid,
        forget: bool,
        confirm: bool,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!(
                    "/organizations/{organization_id}/storage-backends/{backend_id}?forget={forget}&confirm={confirm}"
                ),
                None::<()>.as_ref(),
            )
            .await
    }

    pub async fn artifact_tokens(&self, organization_id: &Uuid) -> ApiResult<ArtifactTokenList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/artifact-tokens"))
            .await
    }

    pub async fn artifact_token_create(
        &self,
        organization_id: &Uuid,
        request: &NewArtifactTokenRequest,
    ) -> ApiResult<NewArtifactTokenResponse> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/artifact-tokens"),
                request,
            )
            .await
    }

    pub async fn artifact_token_revoke(
        &self,
        organization_id: &Uuid,
        token_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/artifact-tokens/{token_id}"),
                None::<()>.as_ref(),
            )
            .await
    }

    pub async fn cache_scopes(&self, organization_id: &Uuid) -> ApiResult<CacheScopeList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/cache-scopes"))
            .await
    }

    pub async fn cache_scope_create(
        &self,
        organization_id: &Uuid,
        request: &NewCacheScopeRequest,
    ) -> ApiResult<NewCacheScopeResponse> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/cache-scopes"),
                request,
            )
            .await
    }

    pub async fn cache_scope_update(
        &self,
        organization_id: &Uuid,
        scope_id: &Uuid,
        request: &CacheScopeUpdateRequest,
    ) -> ApiResult<CacheScope> {
        self.core()
            .put_auth(
                &format!("/organizations/{organization_id}/cache-scopes/{scope_id}"),
                request,
            )
            .await
    }

    pub async fn cache_scope_rotate(
        &self,
        organization_id: &Uuid,
        scope_id: &Uuid,
    ) -> ApiResult<NewCacheScopeResponse> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/cache-scopes/{scope_id}/rotate"),
                &(),
            )
            .await
    }

    pub async fn cache_scope_remove(
        &self,
        organization_id: &Uuid,
        scope_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/cache-scopes/{scope_id}"),
                None::<()>.as_ref(),
            )
            .await
    }

    pub async fn caches(&self, organization_id: &Uuid) -> ApiResult<CacheList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/caches"))
            .await
    }

    pub async fn cache_remove(
        &self,
        organization_id: &Uuid,
        cache_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/caches/{cache_id}"),
                None::<()>.as_ref(),
            )
            .await
    }

    pub async fn run_cache_restores(&self, run_id: &Uuid) -> ApiResult<CacheRestoreList> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/cache-restores"))
            .await
    }

    pub async fn secret_rules(&self, organization_id: &Uuid) -> ApiResult<SecretRuleList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/secret-rules"))
            .await
    }

    pub async fn secret_rule_create(
        &self,
        organization_id: &Uuid,
        rule: &NewSecretRuleRequest,
    ) -> ApiResult<SecretRule> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/secret-rules"),
                rule,
            )
            .await
    }

    pub async fn secret_rule_delete(
        &self,
        organization_id: &Uuid,
        rule_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/secret-rules/{rule_id}"),
                None::<()>.as_ref(),
            )
            .await
    }

    pub async fn run_secret_accesses(&self, run_id: &Uuid) -> ApiResult<RunSecretAccessList> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/secret-accesses"))
            .await
    }

    pub async fn organization_secret_accesses(
        &self,
        organization_id: &Uuid,
        request: &OrganizationSecretAccessListRequest,
    ) -> ApiResult<OrganizationSecretAccessList> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/secret-accesses"),
                request,
            )
            .await
    }
}
