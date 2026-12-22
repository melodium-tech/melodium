//! Secrets of an organization with their rules and accesses, storages of its own, caches and cache
//! scopes, and artifact tokens.

use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    /// Lists the secrets of an organization, without their values.
    ///
    /// Any member of the organization, and core staff (403 otherwise). Each comes with its name,
    /// description, usage, `allow_public_runs`, and who wrote its latest version and when. No
    /// answer of the API ever holds a secret value.
    pub async fn secrets(&self, organization_id: &Uuid) -> ApiResult<SecretList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/secrets"))
            .await
    }

    /// Creates a secret of an organization with its first value, for runs to read.
    ///
    /// Admins and Operators of the organization (403 otherwise). The name is made of segments of
    /// letters, digits, `_`, `.` and `-` separated by `/`, and is not secret itself; the value is
    /// `text` or `base64`, at most 64 KiB, and cannot be read back. Refused with 409 when the name
    /// is taken, and with 400 for an invalid name, an empty or oversized value, or when the plan
    /// allows no more secrets ([`Api::organization_limits`]). The creation is recorded in the audit
    /// events.
    pub async fn secret_create(
        &self,
        organization_id: &Uuid,
        secret: &NewSecretRequest,
    ) -> ApiResult<Secret> {
        self.core()
            .post_auth(&format!("/organizations/{organization_id}/secrets"), secret)
            .await
    }

    /// Writes a new value of a secret of an organization, which its runs read from then on.
    ///
    /// Admins and Operators of the organization (403 otherwise). Earlier versions are kept until
    /// the secret is removed. The write is recorded in the audit events and in
    /// [`Api::secret_accesses`].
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

    /// Changes the description of a secret, or whether public runs may read it.
    ///
    /// Admins of the organization only (403 otherwise). An empty description removes it. The change
    /// is recorded in the audit events.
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

    /// Removes a secret and erases every value it had.
    ///
    /// Admins of the organization only (403 otherwise). The values cannot be recovered; the name
    /// can be used again. The accesses of the removed secret stay readable with
    /// [`Api::organization_secret_accesses`]. The removal is recorded in the audit events.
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

    /// Lists the reads, writes and refusals of one secret, the 500 newest.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). Each tells the run
    /// or member, and the reason of a refusal. A removed secret is refused (403): read its accesses
    /// with [`Api::organization_secret_accesses`].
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

    /// Lists the storages of its own that an organization registered, without their credentials.
    ///
    /// Admins of the organization, and core staff (403 otherwise). Removed storages are not listed;
    /// each comes with its role, status, last check and the error of that check.
    pub async fn storage_backends(&self, organization_id: &Uuid) -> ApiResult<StorageBackendList> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/storage-backends"
            ))
            .await
    }

    /// Checks a bucket and its credentials before registering them, and reports each step.
    ///
    /// Admins of the organization only (403 otherwise). Nothing is registered. Each step of the
    /// report says what the storage answered and which permission it needs.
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

    /// Registers a bucket of its own where an organization keeps its caches and artifacts.
    ///
    /// Admins of the organization only (403 otherwise). The bucket is checked first, as
    /// [`Api::storage_backend_check_new`] does, and refused (422) naming what failed. `endpoint` is
    /// `https://host[:port]`, plain `http` only for a local address. The storage becomes `primary`
    /// when the organization has none. Refused (400) when the organization already has as many
    /// storages as its plan allows. The registration is recorded in the audit events.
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

    /// Checks a registered storage of an organization now, and records the outcome.
    ///
    /// Admins of the organization only (403 otherwise). The answer is the report of each step.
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

    /// Changes the name, role, CORS management or credentials of a storage of an organization.
    ///
    /// Admins of the organization only (403 otherwise). New credentials are checked before they
    /// replace the current ones. The change is recorded in the audit events.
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

    /// Gives the CORS rules a bucket needs when it is set up by hand, without `manage_cors`.
    ///
    /// Admins of the organization only (403 otherwise). The rules hold the origins of this
    /// environment, as `manage_cors` would write them; the render rule is absent where renders are
    /// not available.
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

    /// Lists the unexpired artifacts of which a storage holds the only complete copy of a file.
    ///
    /// Admins of the organization, and core staff (403 otherwise). Read it before
    /// [`Api::storage_backend_remove`], which these artifacts can block.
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

    /// Removes a storage from an organization, so that nothing new goes to it.
    ///
    /// Admins of the organization only (403 otherwise). What the storage holds stays readable,
    /// unless `forget` is true: the API then forgets what it holds and erases its credentials,
    /// deleting nothing from the bucket, and artifacts left without a copy of a file are deleted
    /// for good. Refused with 409 while the storage holds the only copy of artifacts that have not
    /// expired, unless `confirm` is true, and in every case while it holds such a copy of locked
    /// artifacts ([`Api::storage_backend_only_copies`]). The removal is recorded in the audit
    /// events.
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

    /// Lists the artifact tokens of an organization, newest first, revoked ones included.
    ///
    /// Admins of the organization, and core staff (403 otherwise). Token values are never given.
    pub async fn artifact_tokens(&self, organization_id: &Uuid) -> ApiResult<ArtifactTokenList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/artifact-tokens"))
            .await
    }

    /// Creates a read-only token with which outside systems read the artifacts of an organization.
    ///
    /// Admins of the organization only (403 otherwise). The token may be limited to the artifacts
    /// of one run and to names starting with a prefix, and works until `expire_date` or until
    /// revoked; it is accepted by the artifact addresses and the run and group artifact listings
    /// only. It is in the answer only: the API keeps no way to read it again. The creation is
    /// recorded in the audit events.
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

    /// Revokes an artifact token of an organization, which stops working at once.
    ///
    /// Admins of the organization only (403 otherwise). The revocation cannot be undone and is
    /// recorded in the audit events.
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

    /// Lists the cache scopes of an organization, by name.
    ///
    /// Any member of the organization, and core staff (403 otherwise). Each comes with the hint of
    /// its token and its caches, never the token itself.
    pub async fn cache_scopes(&self, organization_id: &Uuid) -> ApiResult<CacheScopeList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/cache-scopes"))
            .await
    }

    /// Creates a cache scope, which keeps apart the caches of the runs that hold its token.
    ///
    /// Admins and Operators of the organization (403 otherwise). A run request naming the scope's
    /// token reads and writes only that scope's caches. The token is in the answer only: the API
    /// keeps no way to read it again. Names are unique among the organization's scopes (409). The
    /// creation is recorded in the audit events.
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

    /// Changes the description of a cache scope, or whether runs without a scope read its caches.
    ///
    /// Admins and Operators of the organization (403 otherwise). The change is recorded in the
    /// audit events.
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

    /// Gives a cache scope a new token, keeping its caches, and lifts its revocation after a leak.
    ///
    /// Admins and Operators of the organization (403 otherwise). The former token stops working,
    /// and the new one is in the answer only. The rotation is recorded in the audit events.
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

    /// Removes a cache scope, and deletes its caches.
    ///
    /// Admins of the organization only (403 otherwise). The caches cannot be recovered. The removal
    /// is recorded in the audit events.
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

    /// Lists the caches of an organization, the most recently used first.
    ///
    /// Any member of the organization, and core staff (403 otherwise). Each comes with its scope,
    /// whether it is public, its current version and how many versions it has; the answer tells
    /// what the organization keeps on the managed bucket and its quota there.
    pub async fn caches(&self, organization_id: &Uuid) -> ApiResult<CacheList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/caches"))
            .await
    }

    /// Deletes a cache of an organization with all its versions.
    ///
    /// Admins and Operators of the organization (403 otherwise). Runs miss the cache from then on,
    /// and it cannot be recovered.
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

    /// Lists the caches a run restored, with the scope each came from and its SHA-256.
    ///
    /// Any member of the run's organization, and core staff (403 otherwise). The list is kept as
    /// long as the run's records, after the caches themselves are gone.
    pub async fn run_cache_restores(&self, run_id: &Uuid) -> ApiResult<CacheRestoreList> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/cache-restores"))
            .await
    }

    /// Lists the rules that decide which runs read and write which secrets of an organization.
    ///
    /// Admins and Operators of the organization (403 otherwise); core staff do not list them.
    pub async fn secret_rules(&self, organization_id: &Uuid) -> ApiResult<SecretRuleList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/secret-rules"))
            .await
    }

    /// Adds a rule deciding which runs read and write the secrets under a name prefix.
    ///
    /// Admins of the organization only (403 otherwise). The prefix `prod` covers `prod` and
    /// `prod/db`, not `production`, and an empty prefix covers every secret. Every matching rule
    /// applies: the run and every run that started it must hold all its `required_tags`, and
    /// `runs_can_write` lets runs write. The rule is recorded in the audit events.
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

    /// Removes a rule on the secrets of an organization.
    ///
    /// Admins of the organization only (403 otherwise). The removal is recorded in the audit
    /// events.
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

    /// Lists the secrets a run read, wrote or was refused, oldest first, each by its name.
    ///
    /// Any member of the run's organization, Lambda members included, and core staff (403
    /// otherwise). Never values. The list stops at the run's 1,000th access, which `truncated`
    /// tells.
    pub async fn run_secret_accesses(&self, run_id: &Uuid) -> ApiResult<RunSecretAccessList> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/secret-accesses"))
            .await
    }

    /// Lists the reads, writes and refusals across the secrets of an organization, newest first.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). Removed secrets
    /// are included, with the name they had. `request` filters by kind, run, member and date, and
    /// pages by 100, 500 at most.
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
