use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    pub async fn api_version(&self) -> ApiResult<ApiVersion> {
        self.core().get("/api/version").await
    }

    pub async fn auth_logout(&self) -> ApiResult<ApiResponse> {
        let response = self.core().post_auth("/auth/logout", &()).await;

        self.unset_token().await?;

        response
    }

    pub async fn auth_list_success(&self) -> ApiResult<AuthenticationList> {
        self.core().get_auth("/users/me/sessions").await
    }

    pub async fn auth_list_failed(&self) -> ApiResult<FailedAuthenticationList> {
        self.core().get_auth("/users/me/failed-sign-ins").await
    }

    pub async fn auth_revoke(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/users/me/sessions/{id}"), None::<&()>)
            .await
    }

    pub async fn auth_login(&self, data: &GenericLogin) -> ApiResult<ApiResponse> {
        self.core().post("/auth/login", data).await
    }

    pub async fn auth_password(
        &self,
        credentials: &PasswordAuthentication,
    ) -> ApiResult<AuthenticationResponse> {
        let authentication = self.core().post("/auth/password", &credentials).await?;

        match &authentication {
            AuthenticationResponse::Accepted {
                token,
                expiration: _,
            }
            | AuthenticationResponse::AcceptedOnce {
                token,
                expiration: _,
            } => self.set_token(token).await?,
            AuthenticationResponse::NeedsRegistration => {}
            AuthenticationResponse::NeedsSecondFactor { token: _ } => {}
            AuthenticationResponse::Refused => {}
        }

        Ok(authentication)
    }

    pub async fn auth_mfa_login(
        &self,
        login: &SecondFactorLogin,
    ) -> ApiResult<AuthenticationResponse> {
        let authentication = self.core().post("/auth/mfa/login", login).await?;

        if let AuthenticationResponse::Accepted {
            token,
            expiration: _,
        } = &authentication
        {
            self.set_token(token).await?;
        }

        Ok(authentication)
    }

    pub async fn auth_mfa_verify(&self, code: &SecondFactorCode) -> ApiResult<ApiResponse> {
        self.core().post_auth("/auth/mfa/verify", code).await
    }

    pub async fn organization_mfa_policy(
        &self,
        organization_id: &Uuid,
        policy: &OrganizationMfaPolicy,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .put_auth(
                &format!("/organizations/{organization_id}/mfa-policy"),
                policy,
            )
            .await
    }

    pub async fn organization_list(&self, options: &ListRequest) -> ApiResult<OrganizationList> {
        self.core().get_auth_query("/organizations", options).await
    }

    pub async fn organization(&self, id: &Uuid) -> ApiResult<Organization> {
        self.core().get_auth(&format!("/organizations/{id}")).await
    }

    pub async fn organization_users(&self, id: &Uuid) -> ApiResult<UserRoleOrganizationList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/members"))
            .await
    }

    pub async fn organization_member_role(
        &self,
        organization_id: &Uuid,
        user_id: &Uuid,
        change: &MemberRoleChange,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .put_auth(
                &format!("/organizations/{organization_id}/members/{user_id}/role"),
                change,
            )
            .await
    }

    pub async fn organization_member_remove(
        &self,
        organization_id: &Uuid,
        user_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/members/{user_id}"),
                None::<&()>,
            )
            .await
    }

    pub async fn organization_invite(
        &self,
        args: &OrganizationInviteArgs,
    ) -> ApiResult<ApiResponse> {
        let organization_id = &args.organization;

        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/invitations"),
                args,
            )
            .await
    }

    pub async fn organization_authorizations(
        &self,
        id: &Uuid,
    ) -> ApiResult<OrganizationAuthorizations> {
        self.core()
            .get_auth(&format!("/organizations/{id}/authorizations"))
            .await
    }

    pub async fn organization_plans(&self, id: &Uuid) -> ApiResult<PlanList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/plans"))
            .await
    }

    pub async fn organization_subscriptions(&self, id: &Uuid) -> ApiResult<SubscriptionList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/subscriptions"))
            .await
    }

    pub async fn organization_update(
        &self,
        id: &Uuid,
        args: &OrganizationRegistration,
    ) -> ApiResult<DetailedOrganization> {
        self.core()
            .put_auth(&format!("/organizations/{id}"), args)
            .await
    }

    pub async fn organization_billing(&self, id: &Uuid) -> ApiResult<DetailedOrganization> {
        self.core()
            .get_auth(&format!("/organizations/{id}/billing"))
            .await
    }

    pub async fn open_source_apply(
        &self,
        organization_id: &Uuid,
        application: &OpenSourceApplicationRequest,
    ) -> ApiResult<OpenSourceApplication> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/open-source-applications"),
                application,
            )
            .await
    }

    pub async fn open_source_applications(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<OpenSourceApplicationList> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/open-source-applications"
            ))
            .await
    }

    pub async fn open_source_withdraw(
        &self,
        organization_id: &Uuid,
        application_id: &Uuid,
    ) -> ApiResult<OpenSourceApplication> {
        self.core()
            .post_auth(
                &format!(
                    "/organizations/{organization_id}/open-source-applications/{application_id}/withdraw"
                ),
                &(),
            )
            .await
    }

    pub async fn register(&self, args: &GenericRegistration) -> ApiResult<AuthenticationResponse> {
        let authentication = self.core().post("/register", args).await?;

        match &authentication {
            AuthenticationResponse::Accepted {
                token,
                expiration: _,
            }
            | AuthenticationResponse::AcceptedOnce {
                token,
                expiration: _,
            } => self.set_token(token).await?,
            AuthenticationResponse::NeedsRegistration => {}
            AuthenticationResponse::NeedsSecondFactor { token: _ } => {}
            AuthenticationResponse::Refused => {}
        }

        Ok(authentication)
    }

    pub async fn register_user(&self, user: &NewUserRegistration) -> ApiResult<User> {
        self.core().post_auth("/users", user).await
    }

    pub async fn user_me(&self) -> ApiResult<DetailedUser> {
        self.core().get_auth("/users/me").await
    }

    pub async fn user_organizations(&self) -> ApiResult<UserRoleOrganizationList> {
        self.core().get_auth("/users/me/organizations").await
    }

    pub async fn user_profile_update(&self, profile: &UserProfile) -> ApiResult<DetailedUser> {
        self.core().put_auth("/users/me/profile", profile).await
    }

    pub async fn user_profile_update_user(
        &self,
        user_id: &Uuid,
        profile: &UserProfile,
    ) -> ApiResult<DetailedUser> {
        self.core()
            .put_auth(&format!("/users/{user_id}/profile"), profile)
            .await
    }

    pub async fn user_profile(&self, user_id: &Uuid) -> ApiResult<UserProfile> {
        self.core()
            .get_auth(&format!("/users/{user_id}/profile"))
            .await
    }

    pub async fn user_set_password(&self, password: &SetPassword) -> ApiResult<ApiResponse> {
        self.core().put_auth("/users/me/password", password).await
    }

    pub async fn demo_feedback(&self, feedback: &FeedbackForm) -> ApiResult<ApiResponse> {
        self.core().post("/demo/feedback", feedback).await
    }

    pub async fn project_migration_list(&self) -> ApiResult<ProjectMigrationList> {
        self.core().get_auth("/migrations").await
    }

    pub async fn project_migration_new(
        &self,
        data: &ProjectMigrationNew,
    ) -> ApiResult<ApiResponse> {
        self.core().post_auth("/migrations", data).await
    }

    pub async fn project_migration_download_full(&self, migration_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_auth(&format!("/migrations/{migration_id}/archives/full"))
            .await
    }

    pub async fn project_migration_download_light(&self, migration_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_auth(&format!("/migrations/{migration_id}/archives/light"))
            .await
    }

    pub async fn project_migration_download_log(&self, migration_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_auth(&format!("/migrations/{migration_id}/log"))
            .await
    }

    pub async fn token_disclosures(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<TokenDisclosureList> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/token-disclosures"
            ))
            .await
    }

    pub async fn public_run(&self, run_id: &Uuid) -> ApiResult<PublicExecutionRun> {
        self.core().get(&format!("/public/runs/{run_id}")).await
    }

    pub async fn public_run_render_grant(&self, run_id: &Uuid) -> ApiResult<RenderGrant> {
        self.core()
            .post(&format!("/public/runs/{run_id}/renders/grant"), &())
            .await
    }

    pub async fn public_run_artifacts(&self, run_id: &Uuid) -> ApiResult<ArtifactList> {
        self.core()
            .get(&format!("/public/runs/{run_id}/artifacts"))
            .await
    }

    pub async fn public_run_errors(&self, run_id: &Uuid) -> ApiResult<ExecutionRunErrorsResponse> {
        self.core()
            .get(&format!("/public/runs/{run_id}/errors"))
            .await
    }

    pub async fn public_group_runs(&self, group_id: &Uuid) -> ApiResult<PublicExecutionRunList> {
        self.core()
            .get(&format!("/public/groups/{group_id}/runs"))
            .await
    }

    pub async fn public_organization_runs(
        &self,
        organization_id: &Uuid,
        options: &ExecutionRunListRequest,
    ) -> ApiResult<PublicExecutionRunList> {
        self.core()
            .get_query(
                &format!("/public/organizations/{organization_id}/runs"),
                options,
            )
            .await
    }

    pub async fn public_organization_groups(
        &self,
        organization_id: &Uuid,
        options: &ExecutionRunListRequest,
    ) -> ApiResult<PublicExecutionRunGroupList> {
        self.core()
            .get_query(
                &format!("/public/organizations/{organization_id}/groups"),
                options,
            )
            .await
    }

    pub async fn public_run_logs_chunks(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingChunks> {
        self.core()
            .get(&format!("/public/runs/{run_id}/logs/chunks"))
            .await
    }

    pub async fn public_run_logs(
        &self,
        run_id: &Uuid,
        options: &ListRequest,
    ) -> ApiResult<ExecutionReportingChunksDownloadUrls> {
        self.core()
            .get_query(&format!("/public/runs/{run_id}/logs"), options)
            .await
    }

    pub async fn public_run_program_dump(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingDownloadUrl> {
        self.core()
            .get(&format!("/public/runs/{run_id}/program-dump"))
            .await
    }

    // Limits, usage and listings across an organization. Core staff read these for any
    // organization, as they read its runs.

    pub async fn plans_catalog(&self) -> ApiResult<PlanCatalog> {
        self.core().get("/plans/catalog").await
    }

    pub async fn organization_rename(
        &self,
        organization_id: &Uuid,
        name: &OrganizationDisplayName,
    ) -> ApiResult<DetailedOrganization> {
        self.core()
            .put_auth(
                &format!("/organizations/{organization_id}/display-name"),
                name,
            )
            .await
    }

    pub async fn provenance_keys(&self) -> ApiResult<ProvenanceKeyList> {
        self.core().get("/provenance/keys").await
    }

    pub async fn user(&self, user_id: &Uuid) -> ApiResult<User> {
        self.core().get_auth(&format!("/users/{user_id}")).await
    }

    pub async fn user_organizations_list(
        &self,
        user_id: &Uuid,
    ) -> ApiResult<UserRoleOrganizationList> {
        self.core()
            .get_auth(&format!("/users/{user_id}/organizations"))
            .await
    }

    pub async fn demo_register(&self, registration: &DemoRegistration) -> ApiResult<ApiResponse> {
        self.core().post("/demo/register", registration).await
    }

    pub async fn project_migration_update(
        &self,
        migration_id: &Uuid,
        status: &ProjectMigrationStatus,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .patch_auth(&format!("/migrations/{migration_id}"), status)
            .await
    }

    pub async fn token_check(&self) -> ApiResult<TokenCheck> {
        self.core().get_auth("/token/check").await
    }

    pub async fn token_revoke(&self, request: &TokenRevocationRequest) -> ApiResult<()> {
        self.core().post_no_content("/token/revoke", request).await
    }

    pub async fn organization_audit(
        &self,
        organization_id: &Uuid,
        request: &AuditListRequest,
    ) -> ApiResult<AuditEventList> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/audit-events"),
                request,
            )
            .await
    }

    pub async fn organization_audit_export(
        &self,
        organization_id: &Uuid,
        request: &AuditListRequest,
    ) -> ApiResult<String> {
        self.core()
            .get_auth_query_text(
                &format!("/organizations/{organization_id}/audit-events.csv"),
                request,
            )
            .await
    }
}
