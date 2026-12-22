//! Where runs execute: clusters and their tokens, provider credentials and what they offer, the
//! machines and resources spawned with them and the calls made to providers, spawn policies and
//! their decisions, and image aliases.

use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    /// Creates a token that a cluster of an organization registers and works with.
    ///
    /// Admins and Operators of the organization, for self-managed clusters, and core staff, for any
    /// service mode (403 otherwise); a recent [`Api::auth_mfa_verify`] is needed when the caller
    /// has a second factor (428 until then). The token is in the answer only: the API keeps no way
    /// to read it again. The creation is recorded in the audit events.
    pub async fn execution_cluster_token_create(
        &self,
        auth: &NewExecutionClusterAuthenticationToken,
    ) -> ApiResult<NewExecutionClusterAuthenticationTokenResponse> {
        self.core().post_auth("/cluster-tokens", auth).await
    }

    /// Revokes a cluster token, which stops working at once.
    ///
    /// Admins and Operators of the organization for a self-managed cluster's token, core staff for
    /// a shared or dedicated one (403 otherwise). The revocation cannot be undone and is recorded
    /// in the audit events.
    pub async fn execution_cluster_token_revoke(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/cluster-tokens/{id}"), None::<()>.as_ref())
            .await
    }

    /// Lists the cluster tokens of an organization, without their values.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise).
    pub async fn execution_cluster_token_list(
        &self,
        id: &Uuid,
    ) -> ApiResult<ExecutionClusterAuthenticationTokenList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/cluster-tokens"))
            .await
    }

    /// Gives a cluster, with its details.
    ///
    /// Admins and Operators of its organization, and core staff (403 otherwise).
    pub async fn execution_cluster(
        &self,
        cluster_id: &Uuid,
    ) -> ApiResult<DetailedExecutionCluster> {
        self.core()
            .get_auth(&format!("/clusters/{cluster_id}"))
            .await
    }

    /// Lists every cluster, the most recently added first, for core staff.
    ///
    /// Refused (403) to anyone else. `options` pages the list, 100 clusters when it gives no
    /// `limit`.
    pub async fn execution_cluster_list(
        &self,
        options: &ListRequest,
    ) -> ApiResult<ExecutionClusterList> {
        self.core()
            .get_auth_query(&format!("/clusters"), options)
            .await
    }

    /// Lists the clusters of an organization, with the shared clusters the caller may use.
    ///
    /// Any member of the organization, and core staff (403 otherwise). `options` pages the list.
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

    /// Deregisters a cluster, for the cluster itself.
    ///
    /// The token of the client must be a cluster token of the cluster's organization, not a user
    /// session (403 otherwise). The cluster is kept as removed, with `deregistered` as its reason.
    pub async fn execution_cluster_delete(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/clusters/{id}"), None::<()>.as_ref())
            .await
    }

    /// Registers the credentials of a cloud provider account for the runs of an organization.
    ///
    /// Admins and Operators of the organization (403 otherwise), after a recent
    /// [`Api::auth_mfa_verify`] when they have a second factor (428 until then). The credentials
    /// are checked as [`Api::provider_authentication_check`] does, and refused (422) when a zone
    /// rejects them or a permission runs need is missing. A Clever Cloud token needs its
    /// `token_expiration` (400 otherwise). The calls made to the provider are recorded in
    /// [`Api::provider_api_calls_organization`], and the addition in the audit events. The
    /// credentials are never given back.
    pub async fn provider_authentication_add(
        &self,
        request: &ProviderAuthenticationRequest,
    ) -> ApiResult<ProviderAuthentication> {
        self.core().post_auth("/provider-keys", request).await
    }

    /// Checks that cloud provider credentials allow everything runs need, without registering them.
    ///
    /// Admins and Operators of the organization (403 otherwise). It calls the provider in each zone
    /// of the credentials and reports, zone by zone and permission by permission, what is granted.
    /// The calls are recorded in [`Api::provider_api_calls_organization`].
    pub async fn provider_authentication_check(
        &self,
        request: &ProviderAuthenticationRequest,
    ) -> ApiResult<ProviderPermissionReport> {
        self.core().post_auth("/provider-keys/check", request).await
    }

    /// Lists the provider credentials of an organization, without their secret parts.
    ///
    /// Any member of the organization (403 otherwise).
    pub async fn provider_authentication_list(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<ProviderAuthenticationList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/provider-keys"))
            .await
    }

    /// Removes provider credentials from an organization, so that no run spawns with them any more.
    ///
    /// Admins and Operators of the organization (403 otherwise), after a recent
    /// [`Api::auth_mfa_verify`] when they have a second factor (428 until then). The removal is
    /// recorded in the audit events.
    pub async fn provider_authentication_delete(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/provider-keys/{id}"), None::<()>.as_ref())
            .await
    }

    /// Replaces the zones that provider credentials cover.
    ///
    /// Admins and Operators of the organization (403 otherwise), after a recent
    /// [`Api::auth_mfa_verify`] when they have a second factor (428 until then). Only the zones
    /// added are checked, as at registration, and the credentials stay unchanged when one is
    /// refused (422).
    pub async fn provider_authentication_zones(
        &self,
        id: &Uuid,
        request: &ProviderAuthenticationZonesRequest,
    ) -> ApiResult<ProviderAuthentication> {
        self.core()
            .patch_auth(&format!("/provider-keys/{id}"), request)
            .await
    }

    /// Lists the providers, with the zones and storage regions the API knows for each.
    ///
    /// Public. The list is not exhaustive: credentials and storage backends may name a place it
    /// does not list. `request.provider`, a name or short name, keeps one provider; one the API
    /// does not know is refused (400).
    pub async fn provider_zones(&self, request: &ProviderZonesRequest) -> ApiResult<ProviderZones> {
        self.core().get_query("/provider-zones", request).await
    }

    /// Lists the machine types that provider credentials can spawn, zone by zone.
    ///
    /// Any member of the credentials' organization (403 otherwise). It asks the provider, and the
    /// calls are recorded in [`Api::provider_api_calls_organization`].
    pub async fn provider_instance_types(
        &self,
        auth_id: &Uuid,
    ) -> ApiResult<ProviderInstanceTypeList> {
        self.core()
            .get_auth(&format!("/provider-keys/{auth_id}/instance-types"))
            .await
    }

    /// Lists the system images that provider credentials can boot machines from, zone by zone.
    ///
    /// Any member of the credentials' organization (403 otherwise). It asks the provider, and the
    /// calls are recorded in [`Api::provider_api_calls_organization`].
    pub async fn provider_images(&self, auth_id: &Uuid) -> ApiResult<ProviderImageList> {
        self.core()
            .get_auth(&format!("/provider-keys/{auth_id}/images"))
            .await
    }

    /// Gives a machine that the API spawned on a provider for a run.
    ///
    /// Any member of the organization owning the credentials it was spawned with (403 otherwise).
    pub async fn provider_instance(&self, instance_id: &Uuid) -> ApiResult<ProviderInstanceInfo> {
        self.core()
            .get_auth(&format!("/instances/{instance_id}"))
            .await
    }

    /// Lists the machines spawned with given provider credentials.
    ///
    /// Any member of the credentials' organization (403 otherwise).
    pub async fn provider_instances(&self, auth_id: &Uuid) -> ApiResult<ProviderInstanceList> {
        self.core()
            .get_auth(&format!("/provider-keys/{auth_id}/instances"))
            .await
    }

    /// Lists the machines spawned for the runs of an organization, the latest spawned first.
    ///
    /// Any member of the organization (403 otherwise). Each provider is paged on its own, so a page
    /// can hold more machines than `options.limit`.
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

    /// Lists the calls made to cloud providers with an organization's credentials, latest first.
    ///
    /// Admins of the organization, and core staff (403 otherwise).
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

    /// Closes by hand the release of a spawn whose resources were deleted outside the API.
    ///
    /// Admins of the spawn's organization only (403 otherwise); `note` says what was done, 1 to
    /// 1000 characters (400 otherwise). It tries one more release first: when the provider confirms
    /// everything gone, the release ends as usual; when it rejects the credentials, the release is
    /// closed by hand, keeping the caller and the note. Otherwise nothing is closed and the answer
    /// gives the error. A release already done, or never requested, is refused (400).
    pub async fn provider_spawn_released_by_hand(
        &self,
        spawn_id: &Uuid,
        request: &ReleaseByHandRequest,
    ) -> ApiResult<ReleaseByHandResponse> {
        self.core()
            .post_auth(&format!("/spawns/{spawn_id}/released-by-hand"), request)
            .await
    }

    /// Lists the resources created on the provider accounts of an organization, latest first.
    ///
    /// Admins of the organization, and core staff (403 otherwise). Each tells where its release
    /// stands.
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

    /// Gives the spawn policy of an organization: its active version and its latest 50 versions.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). It warns about
    /// what the active version names that the organization's credentials no longer offer.
    pub async fn spawn_policy(&self, organization_id: &Uuid) -> ApiResult<SpawnPolicyState> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/spawn-policy"))
            .await
    }

    /// Gives one version of the spawn policy of an organization, with its document.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). An unknown
    /// `number` is refused (403).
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

    /// Writes a new version of the spawn policy of an organization, without activating it.
    ///
    /// Admins of the organization only (403 otherwise). Every rule is checked against the
    /// organization's credentials, and every issue is reported at once (400). A document is at most
    /// 64 KiB, and an organization writes at most 50 versions in 24 hours (429 past that). The
    /// version is recorded in the audit events; [`Api::spawn_policy_activate`] makes it apply.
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

    /// Makes a version of the spawn policy of an organization the one that decides spawns.
    ///
    /// Admins of the organization only (403 otherwise). The version is checked again against the
    /// current credentials, and what they no longer offer comes back as warnings. It applies to the
    /// spawns that follow, and is recorded in the audit events.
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

    /// Shows what a run with given tags and needs would get from a version of a spawn policy, now.
    ///
    /// Admins of the organization only (403 otherwise), as many times an hour as its plans allow
    /// (429 past that). It lists the offers that fit on the organization's credentials, ranked,
    /// those removed and by which rule, and the refusal the run would get. It asks the providers
    /// for their catalogs, and stores nothing else.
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

    /// Replays a version of a spawn policy against the last spawn decisions of an organization.
    ///
    /// Admins of the organization only (403 otherwise), counted with [`Api::spawn_policy_test`]
    /// against the hourly allowance (429 past that). For each run's first attempt it tells what was
    /// chosen then and what the version would choose now, at most 500 decisions. It calls no
    /// provider.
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

    /// Stops applying the spawn policy of an organization, back to the default choice of machines.
    ///
    /// Admins of the organization only (403 otherwise). The versions are kept, and the change is
    /// recorded in the audit events.
    pub async fn spawn_policy_deactivate(&self, organization_id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/spawn-policy/active"),
                None::<()>.as_ref(),
            )
            .await
    }

    /// Lists the spawn attempts of the runs of an organization, latest first.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). Attempts are
    /// listed whether a policy applied or not, 50 when `request` gives no `limit`, 100 at most.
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

    /// Gives one spawn decision of an organization, with the input it was taken on.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise).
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

    /// Lists the image aliases of an organization, by alias then provider.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise).
    pub async fn image_aliases(&self, organization_id: &Uuid) -> ApiResult<ImageAliasList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/image-aliases"))
            .await
    }

    /// Sets the image an alias names on one provider, replacing what it named there.
    ///
    /// Admins of the organization only (403 otherwise). `provider` is `scaleway`, `amazon` or
    /// `clever_cloud`, or `scw`, `aws`, `cc`. Runs declaring `image: "<alias>"` then spawn that
    /// image, on the providers the alias is set on only. A malformed alias or reference is refused
    /// (400). The change is recorded in the audit events.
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

    /// Removes the image an alias names on one provider.
    ///
    /// Admins of the organization only (403 otherwise). `success` is false when the alias named
    /// nothing there. The removal is recorded in the audit events.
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
