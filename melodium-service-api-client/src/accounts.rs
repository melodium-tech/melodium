//! Sign-in, sessions and the second factor; organizations, their members, billing profile, plans
//! and audit log; users and registration; open-source applications; migrations of CI/CD projects;
//! leaked tokens; and the public pages of public runs, readable without an account.

use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    /// Gives the version of the API, with the commit and the date it was built from.
    ///
    /// Public.
    pub async fn api_version(&self) -> ApiResult<ApiVersion> {
        self.core().get("/api/version").await
    }

    /// Ends the session of the client's token, and drops the token from the client.
    ///
    /// The client drops its token whether the call succeeds or not. A token that is not a user
    /// session token is refused (403).
    pub async fn auth_logout(&self) -> ApiResult<ApiResponse> {
        let response = self.core().post_auth("/auth/logout", &()).await;

        self.unset_token().await?;

        response
    }

    /// Lists the sessions of the signed-in user, newest first, at most 100.
    ///
    /// Ended and expired sessions are listed with the open ones.
    pub async fn auth_list_success(&self) -> ApiResult<AuthenticationList> {
        self.core().get_auth("/users/me/sessions").await
    }

    /// Lists the failed sign-ins of the signed-in user, newest first, at most 100.
    ///
    /// A failure is a wrong password or a wrong second-factor code.
    pub async fn auth_list_failed(&self) -> ApiResult<FailedAuthenticationList> {
        self.core().get_auth("/users/me/failed-sign-ins").await
    }

    /// Ends one session of the signed-in user, as [`Api::auth_list_success`] lists it.
    ///
    /// `success` is false when the session is not one of the user's. An unknown `id` is refused
    /// (403).
    pub async fn auth_revoke(&self, id: &Uuid) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(&format!("/users/me/sessions/{id}"), None::<&()>)
            .await
    }

    /// Sends a one-time sign-in code to an email address.
    ///
    /// Public. The code has 6 digits and is valid for 15 minutes; give it as the password of
    /// [`Api::auth_password`]. For an existing account it replaces the code sent before. An address
    /// without an account gets a code too, to register with [`Api::register`]. The answer is a
    /// success in every case, so that it never tells whether an account exists.
    pub async fn auth_login(&self, data: &GenericLogin) -> ApiResult<ApiResponse> {
        self.core().post("/auth/login", data).await
    }

    /// Signs in with an email address and a password, or the code sent by [`Api::auth_login`].
    ///
    /// Public. On `accepted`, the client keeps the session token, valid for 6 days.
    /// `needs_second_factor` asks for [`Api::auth_mfa_login`] within 5 minutes, and
    /// `needs_registration` tells that the code is valid for an address without an account, to give
    /// to [`Api::register`]. `refused` answers a wrong password or code, a password tried within 5
    /// seconds of a wrong one, and any password once 3 wrong ones were tried: signing in with a
    /// code and setting a new password ([`Api::user_set_password`]) lifts that.
    pub async fn auth_password(
        &self,
        credentials: &PasswordAuthentication,
    ) -> ApiResult<AuthenticationResponse> {
        let authentication = self.core().post("/auth/password", &credentials).await?;

        match &authentication {
            AuthenticationResponse::Accepted {
                token,
                expiration: _,
            } => self.set_token(token).await?,
            AuthenticationResponse::NeedsRegistration => {}
            AuthenticationResponse::NeedsSecondFactor { token: _ } => {}
            AuthenticationResponse::Refused => {}
        }

        Ok(authentication)
    }

    /// Completes a sign-in that answered `needs_second_factor`, with an app or recovery code.
    ///
    /// Public. On `accepted`, the client keeps the session token, valid for 6 days, and the session
    /// counts as having just entered its second factor ([`Api::auth_mfa_verify`]). A wrong code
    /// answers `refused` and the sign-in keeps waiting for its 5 minutes; 5 wrong codes in 15
    /// minutes give 429. Using a recovery code emails the user how many are left.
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

    /// Enters a second-factor code, so that the session may make sensitive changes for 10 minutes.
    ///
    /// The methods that need it answer 428 until it is done. `success` is false for a wrong code,
    /// and 5 wrong codes in 15 minutes give 429.
    pub async fn auth_mfa_verify(&self, code: &SecondFactorCode) -> ApiResult<ApiResponse> {
        self.core().post_auth("/auth/mfa/verify", code).await
    }

    /// Requires a second factor from every member of an organization, or stops requiring it.
    ///
    /// Admins of the organization only, after a recent [`Api::auth_mfa_verify`] when they have a
    /// second factor (428 until then); requiring it needs the Admin to have one (428 otherwise).
    /// While it is required, members without a second factor are refused (403) as if they were not
    /// members. The change is recorded in the audit events of the organization.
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

    /// Lists every organization, the most recently registered first, for core staff.
    ///
    /// Refused (403) to anyone else. `options` pages the list, 100 organizations when it gives no
    /// `limit`.
    pub async fn organization_list(&self, options: &ListRequest) -> ApiResult<OrganizationList> {
        self.core().get_auth_query("/organizations", options).await
    }

    /// Creates an organization, with the logged-in user as its Admin, and gives its id.
    ///
    /// Any user, after a recent [`Api::auth_mfa_verify`] when they have a second factor (428 until
    /// then). A user is Admin of 3 organizations at most (409 otherwise), and `core` is not a type
    /// to create (403). The organization has no plan: subscribe one, or redeem a coupon.
    pub async fn organization_create(&self, args: &OrganizationRegistration) -> ApiResult<Uuid> {
        self.core().post_auth("/organizations", args).await
    }

    /// Lists the email domains of an organization, with the `TXT` record that proves each.
    ///
    /// Admins of the organization, and core staff (403 otherwise).
    pub async fn organization_domains(&self, id: &Uuid) -> ApiResult<OrganizationDomainList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/domains"))
            .await
    }

    /// Declares an email domain, to be proved with the `TXT` record the answer gives.
    ///
    /// Admins of the organization, after a recent [`Api::auth_mfa_verify`] when they have a second
    /// factor (428 until then). A public mail provider is refused (403), and a domain already
    /// declared is 409. Publish the record, then call [`Api::organization_domain_verify`]. A
    /// verified domain is checked again every day, and suspended after 7 days without its record.
    /// While an organization has a verified domain, `register_user` only creates accounts for
    /// its verified domains.
    pub async fn organization_domain_add(
        &self,
        id: &Uuid,
        request: &OrganizationDomainRequest,
    ) -> ApiResult<OrganizationDomain> {
        self.core()
            .post_auth(&format!("/organizations/{id}/domains"), request)
            .await
    }

    /// Looks for the record of a domain now, and gives where it stands.
    ///
    /// Admins of the organization (403 otherwise). A domain another organization has verified is
    /// 409.
    pub async fn organization_domain_verify(
        &self,
        id: &Uuid,
        domain_id: &Uuid,
    ) -> ApiResult<OrganizationDomain> {
        self.core()
            .post_auth(
                &format!("/organizations/{id}/domains/{domain_id}/verify"),
                &(),
            )
            .await
    }

    /// Removes a domain.
    ///
    /// Admins of the organization, after a recent [`Api::auth_mfa_verify`] when they have a second
    /// factor (428 until then).
    pub async fn organization_domain_remove(
        &self,
        id: &Uuid,
        domain_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .delete_auth(
                &format!("/organizations/{id}/domains/{domain_id}"),
                None::<()>.as_ref(),
            )
            .await
    }

    /// Gives an organization by its id.
    ///
    /// Members of the organization only, Lambda members included (403 otherwise).
    pub async fn organization(&self, id: &Uuid) -> ApiResult<Organization> {
        self.core().get_auth(&format!("/organizations/{id}")).await
    }

    /// Lists the members of an organization, with their role and whether they have a second factor.
    ///
    /// Admins of the organization, and core staff (403 otherwise).
    pub async fn organization_users(&self, id: &Uuid) -> ApiResult<UserRoleOrganizationList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/members"))
            .await
    }

    /// Changes the role of a member of an organization.
    ///
    /// Admins of the organization only, after a recent [`Api::auth_mfa_verify`] when they have a
    /// second factor (428 until then). The role applies from the member's next request and is
    /// recorded in the audit events of the organization. Giving the role the member already has
    /// changes nothing. Refused with 403 when the caller is not an Admin, or `user_id` is not a
    /// member or is core staff, and with 409 when it would leave the organization without an Admin.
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

    /// Removes a member from an organization, and revokes the run tokens they created there.
    ///
    /// Admins of the organization only, after a recent [`Api::auth_mfa_verify`] when they have a
    /// second factor (428 until then). An Admin may remove themselves while another Admin remains.
    /// The removal is recorded in the audit events; to come back, the user has to be invited again.
    /// Refused with 403 when the caller is not an Admin, or `user_id` is not a member or is core
    /// staff, and with 409 when it would leave the organization without an Admin.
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

    /// Invites an email address to join an organization as a Lambda member.
    ///
    /// Admins of the organization, and core staff. The address receives a code valid for 48 hours,
    /// to give as the password of [`Api::auth_password`], which adds the account to the
    /// organization, or to [`Api::register`] for an address without an account. `success` is false,
    /// not an error, when the caller may not invite. The invitation is recorded in the audit
    /// events.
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

    /// Tells what the caller may see in an organization, from their role, for user interfaces.
    ///
    /// Any member, and core staff, who get the authorizations of their staff role (403 otherwise).
    pub async fn organization_authorizations(
        &self,
        id: &Uuid,
    ) -> ApiResult<OrganizationAuthorizations> {
        self.core()
            .get_auth(&format!("/organizations/{id}/authorizations"))
            .await
    }

    /// Lists the plans of an organization, the latest renewed first, ended ones included.
    ///
    /// Any member, and core staff (403 otherwise).
    pub async fn organization_plans(&self, id: &Uuid) -> ApiResult<PlanList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/plans"))
            .await
    }

    /// Lists the subscriptions of an organization to plans, newest first.
    ///
    /// Admins of the organization, and core staff (403 otherwise).
    pub async fn organization_subscriptions(&self, id: &Uuid) -> ApiResult<SubscriptionList> {
        self.core()
            .get_auth(&format!("/organizations/{id}/subscriptions"))
            .await
    }

    /// Changes the billing profile of an organization, its display name included.
    ///
    /// Admins of the organization, and core staff (403 otherwise). A VAT number is checked against
    /// the EU register: one the register says does not exist is refused (422), and one it cannot
    /// check for now is kept with `vat_number_verified` false. Without `address`, the address on
    /// file stays. [`Api::organization_rename`] changes only the display name.
    pub async fn organization_update(
        &self,
        id: &Uuid,
        args: &OrganizationRegistration,
    ) -> ApiResult<DetailedOrganization> {
        self.core()
            .put_auth(&format!("/organizations/{id}"), args)
            .await
    }

    /// Gives the billing profile of an organization: legal name, VAT number and its check, address.
    ///
    /// Admins of the organization, and core staff (403 otherwise). Members read the rest with
    /// [`Api::organization`].
    pub async fn organization_billing(&self, id: &Uuid) -> ApiResult<DetailedOrganization> {
        self.core()
            .get_auth(&format!("/organizations/{id}/billing"))
            .await
    }

    /// Applies for the free `open_source` plan for an organization, to be reviewed by core staff.
    ///
    /// Admins of the organization only (403 otherwise). Submitting grants nothing yet; once
    /// approved, every run the organization starts is public. `public_runs_accepted` must be true
    /// (400 otherwise). Refused with 409 while the organization has a pending application, or an
    /// `open_source` plan that does not end within 30 days.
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

    /// Lists the applications of an organization for the `open_source` plan, newest first.
    ///
    /// Admins of the organization only (403 otherwise).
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

    /// Withdraws a pending application of an organization for the `open_source` plan.
    ///
    /// Admins of the organization only. An application already decided is refused (403).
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

    /// Creates an account with a code sent to its email address, and signs in.
    ///
    /// Public. `token` is a code of [`Api::auth_login`] or of an invitation, or the token of a
    /// social sign-in with an unknown account; `email` is the address it was sent to, and
    /// `user.email` must be the same (403 otherwise). With an invitation the user joins the
    /// inviting organization as a Lambda member, otherwise `organization` is created with the user
    /// as its Admin. On `accepted`, the client keeps the session token, valid for 6 hours.
    pub async fn register(&self, args: &GenericRegistration) -> ApiResult<AuthenticationResponse> {
        let authentication = self.core().post("/register", args).await?;

        match &authentication {
            AuthenticationResponse::Accepted {
                token,
                expiration: _,
            } => self.set_token(token).await?,
            AuthenticationResponse::NeedsRegistration => {}
            AuthenticationResponse::NeedsSecondFactor { token: _ } => {}
            AuthenticationResponse::Refused => {}
        }

        Ok(authentication)
    }

    /// Creates the account of a new user as a Lambda member of an organization.
    ///
    /// Admins of the organization only (403 otherwise). The user is emailed that the account
    /// exists, and signs in with a code of [`Api::auth_login`]. The addition is recorded in the
    /// audit events. Refused with 409 when an account has this email: invite it instead
    /// ([`Api::organization_invite`]).
    pub async fn register_user(&self, user: &NewUserRegistration) -> ApiResult<User> {
        self.core().post_auth("/users", user).await
    }

    /// Gives the account of the signed-in user, with its details.
    pub async fn user_me(&self) -> ApiResult<DetailedUser> {
        self.core().get_auth("/users/me").await
    }

    /// Lists the organizations of the signed-in user, with their role in each.
    pub async fn user_organizations(&self) -> ApiResult<UserRoleOrganizationList> {
        self.core().get_auth("/users/me/organizations").await
    }

    /// Changes the name, language, country and time zone of the signed-in user.
    pub async fn user_profile_update(&self, profile: &UserProfile) -> ApiResult<DetailedUser> {
        self.core().put_auth("/users/me/profile", profile).await
    }

    /// Changes the name, language, country and time zone of a user, for core staff.
    ///
    /// Refused (403) to anyone else.
    pub async fn user_profile_update_user(
        &self,
        user_id: &Uuid,
        profile: &UserProfile,
    ) -> ApiResult<DetailedUser> {
        self.core()
            .put_auth(&format!("/users/{user_id}/profile"), profile)
            .await
    }

    /// Gives the name, language, country and time zone of a user.
    ///
    /// The user themselves, the members of an organization they belong to, and core staff (403
    /// otherwise).
    pub async fn user_profile(&self, user_id: &Uuid) -> ApiResult<UserProfile> {
        self.core()
            .get_auth(&format!("/users/{user_id}/profile"))
            .await
    }

    /// Sets or replaces the password of the signed-in user.
    ///
    /// Needs a recent [`Api::auth_mfa_verify`] when the user has a second factor (428 until then).
    /// The user is emailed about the change.
    pub async fn user_set_password(&self, password: &SetPassword) -> ApiResult<ApiResponse> {
        self.core().put_auth("/users/me/password", password).await
    }

    /// Sends a message of the contact and feedback forms of the website to the team.
    ///
    /// Public. A quote or price request also subscribes its sender to the newsletter.
    pub async fn demo_feedback(&self, feedback: &FeedbackForm) -> ApiResult<ApiResponse> {
        self.core().post("/demo/feedback", feedback).await
    }

    /// Lists the migrations of CI/CD projects the signed-in user started, newest first.
    ///
    /// At most 100.
    pub async fn project_migration_list(&self) -> ApiResult<ProjectMigrationList> {
        self.core().get_auth("/migrations").await
    }

    /// Starts the migration of a CI/CD project, whose outcome the user receives by email.
    ///
    /// At most 5 migrations an hour for a user (403 past that). The migration runs after the call
    /// returns: follow it with [`Api::project_migration_list`], then download what it made.
    pub async fn project_migration_new(
        &self,
        data: &ProjectMigrationNew,
    ) -> ApiResult<ApiResponse> {
        self.core().post_auth("/migrations", data).await
    }

    /// Gives a download link to the full archive of a finished migration of the signed-in user.
    ///
    /// The API answers 202 while the migration runs: ask again later.
    pub async fn project_migration_download_full(&self, migration_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_auth(&format!("/migrations/{migration_id}/archives/full"))
            .await
    }

    /// Gives a download link to the light archive of a finished migration of the signed-in user.
    ///
    /// The API answers 202 while the migration runs: ask again later.
    pub async fn project_migration_download_light(&self, migration_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_auth(&format!("/migrations/{migration_id}/archives/light"))
            .await
    }

    /// Gives a download link to the log of a finished migration of the signed-in user.
    ///
    /// The API answers 202 while the migration runs: ask again later.
    pub async fn project_migration_download_log(&self, migration_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_auth(&format!("/migrations/{migration_id}/log"))
            .await
    }

    /// Lists the tokens of an organization reported as leaked, newest first, at most 500.
    ///
    /// Admins of the organization, and core staff (403 otherwise).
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

    /// Gives a public run, to anyone.
    ///
    /// Public. A private run is answered like a missing one (403).
    pub async fn public_run(&self, run_id: &Uuid) -> ApiResult<PublicExecutionRun> {
        self.core().get(&format!("/public/runs/{run_id}")).await
    }

    /// Grants anyone the right to view the public renders of a public run, for an hour.
    ///
    /// Public. The other artifacts of the run stay out of reach.
    pub async fn public_run_render_grant(&self, run_id: &Uuid) -> ApiResult<RenderGrant> {
        self.core()
            .post(&format!("/public/runs/{run_id}/renders/grant"), &())
            .await
    }

    /// Lists the complete, unexpired public artifacts of a public run, with their files.
    ///
    /// Public. The other artifacts of the run are never listed, even though the run is public.
    pub async fn public_run_artifacts(&self, run_id: &Uuid) -> ApiResult<ArtifactList> {
        self.core()
            .get(&format!("/public/runs/{run_id}/artifacts"))
            .await
    }

    /// Gives the errors a public run reported, an empty list when it reported none.
    ///
    /// Public.
    pub async fn public_run_errors(&self, run_id: &Uuid) -> ApiResult<ExecutionRunErrorsResponse> {
        self.core()
            .get(&format!("/public/runs/{run_id}/errors"))
            .await
    }

    /// Lists the public runs of a group.
    ///
    /// Public. The private runs of the group are left out, and a group without public runs is
    /// answered like a missing one (403).
    pub async fn public_group_runs(&self, group_id: &Uuid) -> ApiResult<PublicExecutionRunList> {
        self.core()
            .get(&format!("/public/groups/{group_id}/runs"))
            .await
    }

    /// Lists the public runs of an organization, newest first.
    ///
    /// Public. An empty first page is answered like a missing organization (403); later pages may
    /// be empty.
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

    /// Lists the groups of an organization that hold public runs, newest first.
    ///
    /// Public. Each group carries only its public runs. An empty first page is answered like a
    /// missing organization (403); later pages may be empty.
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

    /// Counts the log chunks of a public run.
    ///
    /// Public.
    pub async fn public_run_logs_chunks(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<ExecutionReportingChunks> {
        self.core()
            .get(&format!("/public/runs/{run_id}/logs/chunks"))
            .await
    }

    /// Gives download links to log chunks of a public run, at most 10 a call.
    ///
    /// Public. `options.offset` is the first chunk and `options.limit` how many, 10 at most. A run
    /// outside a group has no logs here (403).
    pub async fn public_run_logs(
        &self,
        run_id: &Uuid,
        options: &ListRequest,
    ) -> ApiResult<ExecutionReportingChunksDownloadUrls> {
        self.core()
            .get_query(&format!("/public/runs/{run_id}/logs"), options)
            .await
    }

    /// Gives a download link to the program dump of a public run.
    ///
    /// Public. Refused (403) when the run did not keep a program dump.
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

    /// Gives what each plan allows: secrets, managed storage and retention.
    ///
    /// Public. The answer may be cached for 5 minutes.
    pub async fn plans_catalog(&self) -> ApiResult<PlanCatalog> {
        self.core().get("/plans/catalog").await
    }

    /// Changes the display name of an organization, and nothing else of its billing profile.
    ///
    /// Admins of the organization, and core staff (403 otherwise). An empty name is refused (400).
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

    /// Lists the keys that signed provenance statements, current and retired, oldest first.
    ///
    /// Public. To verify a statement, take the key its signature names (`keyid`).
    pub async fn provenance_keys(&self) -> ApiResult<ProvenanceKeyList> {
        self.core().get("/provenance/keys").await
    }

    /// Gives the account of a user, for core staff.
    ///
    /// Refused (403) to anyone else.
    pub async fn user(&self, user_id: &Uuid) -> ApiResult<User> {
        self.core().get_auth(&format!("/users/{user_id}")).await
    }

    /// Lists the organizations of a user, with their role in each, for core staff.
    ///
    /// Refused (403) to anyone else.
    pub async fn user_organizations_list(
        &self,
        user_id: &Uuid,
    ) -> ApiResult<UserRoleOrganizationList> {
        self.core()
            .get_auth(&format!("/users/{user_id}/organizations"))
            .await
    }

    /// Records a request for a demo, and emails the requester.
    ///
    /// Public.
    pub async fn demo_register(&self, registration: &DemoRegistration) -> ApiResult<ApiResponse> {
        self.core().post("/demo/register", registration).await
    }

    /// Sets the outcome of a migration, for the service that runs migrations.
    ///
    /// The token of the client must be the confirmation key of the migration, not a user session
    /// (403 otherwise). It applies once: `success` is false when the migration is no longer idle. A
    /// completed or failed migration emails the user who started it.
    pub async fn project_migration_update(
        &self,
        migration_id: &Uuid,
        status: &ProjectMigrationStatus,
    ) -> ApiResult<ApiResponse> {
        self.core()
            .patch_auth(&format!("/migrations/{migration_id}"), status)
            .await
    }

    /// Tells whether the token of the client is live, and of which kind.
    ///
    /// Any kind of token. A dead or unknown token gives 401. It changes nothing.
    pub async fn token_check(&self) -> ApiResult<TokenCheck> {
        self.core().get_auth("/token/check").await
    }

    /// Revokes leaked tokens of the API, at most 100 a call, and tells their owners.
    ///
    /// Public, for anyone who found them. The revocation cannot be undone. The API answers the same
    /// whether a token existed or not.
    pub async fn token_revoke(&self, request: &TokenRevocationRequest) -> ApiResult<()> {
        self.core().post_no_content("/token/revoke", request).await
    }

    /// Lists the audit events of an organization, latest first.
    ///
    /// Admins of the organization, and core staff (403 otherwise). `request` filters and pages
    /// them, 100 events when it gives no `limit`, 500 at most; an unknown action or target kind is
    /// refused (400).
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

    /// Exports the audit events of an organization as CSV, latest first, at most 100,000.
    ///
    /// Same callers and filters as [`Api::organization_audit`], without paging: `limit` and
    /// `offset` are ignored, and the oldest events past 100,000 are left out.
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
