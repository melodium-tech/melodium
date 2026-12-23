//! Buying plans and redeeming coupons, the limits of an organization, the Clever Cloud charges of
//! an add-on, and what runs, groups, programs and organizations consumed and cost, with comparisons
//! and recommendations.

use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    /// Gives the plans an organization can buy, with their seat price in each usable currency.
    ///
    /// Admins of the organization, and core staff (403 otherwise). There is one entry per plan and
    /// currency, euros first; `minimum_users` is the current number of members, the least a
    /// subscription may pay for. Pass the chosen entry to [`Api::plan_subscribe`].
    pub async fn plan_suggestion(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<Vec<PlanPaymentSuggestion>> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/plan-suggestions"
            ))
            .await
    }

    /// Starts buying a plan for an organization, and gives the link where the payer pays for it.
    ///
    /// Admins of the organization, and core staff (403 otherwise). Nothing is charged by this call:
    /// the plan becomes active once the payment made at `payment_link` is confirmed. Earlier
    /// purchases of the organization that were never paid are cancelled first. The purchase is
    /// recorded in the audit events. Refused with 403 for an unknown plan, fewer `users` than the
    /// organization has members, a currency or payment method the organization's country or type
    /// cannot use, or a billing profile without its address, or without its VAT number for a
    /// company ([`Api::organization_update`]). Refused with 409 when an earlier card payment turns
    /// out to be already made, so that the payer does not pay twice.
    pub async fn plan_subscribe(
        &self,
        request: &PlanPaymentRequest,
    ) -> ApiResult<PlanPaymentResponse> {
        self.core().post_auth("/subscriptions", request).await
    }

    /// Lists the charges of the Clever Cloud add-on of an organization, newest first.
    ///
    /// Admins of the organization, and core staff (403 otherwise). `current_month` estimates the
    /// month running, and is absent when there is nothing to estimate, as without a running add-on.
    pub async fn organization_clever_cloud_charges(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<CleverCloudCharges> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/clever-cloud/charges"
            ))
            .await
    }

    /// Gives what a run consumed and cost: its machine, its phases, its spawns and its cost lines.
    ///
    /// Any member of the run's organization, and core staff. Resources still up are estimated up to
    /// now. An unknown run is answered like one the caller may not read (403).
    pub async fn run_consumption(&self, run_id: &Uuid) -> ApiResult<RunConsumption> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/consumption"))
            .await
    }

    /// Gives what a group of runs consumed and cost, run by run and as a whole.
    ///
    /// Any member of the group's organization, and core staff. It tells which chain of runs set the
    /// wall-clock time, and how the program, version and entrypoint of the group went over the last
    /// 30 days. An unknown group is answered like one the caller may not read (403).
    pub async fn group_consumption(&self, group_id: &Uuid) -> ApiResult<GroupConsumption> {
        self.core()
            .get_auth(&format!("/groups/{group_id}/consumption"))
            .await
    }

    /// Lists the programs an organization ran over a period, with their executions and cost.
    ///
    /// Any member of the organization, and core staff (403 otherwise). The period is the last 30
    /// days unless `request` gives one, 366 days at most (400 otherwise). Each program comes with
    /// its versions and entrypoints, executions, failures, list cost per currency and last
    /// execution.
    pub async fn organization_programs(
        &self,
        organization_id: &Uuid,
        request: &ProgramListRequest,
    ) -> ApiResult<ProgramList> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/programs"),
                request,
            )
            .await
    }

    /// Gives the statistics of one program of an organization over a period, for each of its parts.
    ///
    /// Any member of the organization, and core staff (403 otherwise). `request` narrows the
    /// program by version (`unversioned` for executions without one), entrypoint, repository and
    /// reference; statistics come per version, entrypoint, root parameter set and distributed run,
    /// with a time series when `bucket` is given. A period without executions gives empty lists,
    /// and a period over 366 days is refused (400).
    pub async fn organization_program_consumption(
        &self,
        organization_id: &Uuid,
        request: &ProgramConsumptionRequest,
    ) -> ApiResult<ProgramConsumption> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/programs/consumption"),
                request,
            )
            .await
    }

    /// Gives the cost of an organization over a period, with its totals, groupings and series.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). The period is the
    /// last 30 days unless `request` gives one, 366 days at most (400 otherwise). Totals are per
    /// currency and never converted, list and effective amounts apart.
    pub async fn organization_consumption(
        &self,
        organization_id: &Uuid,
        request: &OrganizationConsumptionRequest,
    ) -> ApiResult<OrganizationConsumption> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/consumption"),
                request,
            )
            .await
    }

    /// Lists the provider resources of an organization that are up now.
    ///
    /// Any member of the organization, and core staff (403 otherwise). Each says whether its
    /// release is stuck. Only Admins, Operators and core staff get the amounts: what each resource
    /// costs per hour, so far, and since its run ended.
    pub async fn organization_live_consumption(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<LiveConsumption> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/consumption/live"
            ))
            .await
    }

    /// Gives the usage samples of a run, per scope, and their summaries.
    ///
    /// Any member of the run's organization, and core staff. Only the samples still kept are given,
    /// of one scope when `request` names it. An unknown run is answered like one the caller may not
    /// read (403).
    pub async fn run_metrics(
        &self,
        run_id: &Uuid,
        request: &RunMetricsRequest,
    ) -> ApiResult<RunMetrics> {
        self.core()
            .get_auth_query(&format!("/runs/{run_id}/metrics"), request)
            .await
    }

    /// Compares two sides of a program of an organization over a period, cost difference included.
    ///
    /// Any member of the organization, and core staff (403 otherwise). Each side is `version:<v>`,
    /// `unversioned`, `entrypoint:<path::name>`, `parameters:<sha256>` (a root parameter set) or
    /// `execution:<group id>`; a side that names nothing, or a bad period, is refused (400). The
    /// comparison is flagged `low_confidence` below 3 executions on a side.
    pub async fn organization_program_compare(
        &self,
        organization_id: &Uuid,
        request: &ProgramCompareRequest,
    ) -> ApiResult<ProgramComparison> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/programs/compare"),
                request,
            )
            .await
    }

    /// Lists what an organization could change to spend less, the largest estimated saving first.
    ///
    /// Any member of the organization, and core staff (403 otherwise). It is worked out at the call
    /// over the last 30 days, and no recommendation stands on fewer than 5 executions but those
    /// about stuck releases. Only Admins, Operators and core staff get the amounts of failed spawns
    /// and stuck releases.
    pub async fn organization_recommendations(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<RecommendationList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/recommendations"))
            .await
    }

    /// Redeems a coupon code for an organization, which gets a trial of the Pro plan.
    ///
    /// Admins of the organization only (403 otherwise), a few attempts a minute (429 past that).
    /// The trial starts at once, for the duration the coupon gives, and its end date is emailed to
    /// the organization; it is recorded in the audit events. A code that cannot be used, one the
    /// organization already used, or an organization that already has the Pro limits, is refused
    /// (400), with the same message for every unusable code.
    pub async fn coupon_redeem(
        &self,
        organization_id: &Uuid,
        request: &CouponRedemptionRequest,
    ) -> ApiResult<Plan> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/coupon-redemptions"),
                request,
            )
            .await
    }

    /// Gives the plan of an organization, what it allows, and how much of it the organization uses.
    ///
    /// Any member of the organization, and core staff (403 otherwise). These are the limits the API
    /// enforces.
    pub async fn organization_limits(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<OrganizationLimits> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/limits"))
            .await
    }
}
