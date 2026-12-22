use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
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

    pub async fn plan_subscribe(
        &self,
        request: &PlanPaymentRequest,
    ) -> ApiResult<PlanPaymentResponse> {
        self.core().post_auth("/subscriptions", request).await
    }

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

    pub async fn run_consumption(&self, run_id: &Uuid) -> ApiResult<RunConsumption> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/consumption"))
            .await
    }

    pub async fn group_consumption(&self, group_id: &Uuid) -> ApiResult<GroupConsumption> {
        self.core()
            .get_auth(&format!("/groups/{group_id}/consumption"))
            .await
    }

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

    pub async fn run_metrics(
        &self,
        run_id: &Uuid,
        request: &RunMetricsRequest,
    ) -> ApiResult<RunMetrics> {
        self.core()
            .get_auth_query(&format!("/runs/{run_id}/metrics"), request)
            .await
    }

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

    pub async fn organization_recommendations(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<RecommendationList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/recommendations"))
            .await
    }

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

    pub async fn organization_limits(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<OrganizationLimits> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/limits"))
            .await
    }
}
