use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    pub async fn run_inventory(&self, run_id: &Uuid) -> ApiResult<RunInventory> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/inventory"))
            .await
    }

    pub async fn organization_inventory_export(
        &self,
        organization_id: &Uuid,
        request: &InventoryExportRequest,
    ) -> ApiResult<InventoryExport> {
        let request = InventoryExportRequest {
            format: None,
            ..request.clone()
        };
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/inventory"),
                &request,
            )
            .await
    }

    pub async fn organization_inventory_search(
        &self,
        organization_id: &Uuid,
        request: &InventorySearchRequest,
    ) -> ApiResult<InventorySearchResult> {
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/inventory/search"),
                request,
            )
            .await
    }

    pub async fn run_findings(
        &self,
        run_id: &Uuid,
        request: &InventoryFindingsRequest,
    ) -> ApiResult<InventoryFindingPage> {
        self.core()
            .get_auth_query(&format!("/runs/{run_id}/vulnerabilities"), request)
            .await
    }

    pub async fn organization_vulnerability_incident(
        &self,
        organization_id: &Uuid,
        vulnerability_id: &str,
    ) -> ApiResult<VulnerabilityIncident> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/vulnerabilities/{vulnerability_id}/incident"
            ))
            .await
    }

    pub async fn organization_vulnerability_export(
        &self,
        organization_id: &Uuid,
        request: &InventoryExportRequest,
    ) -> ApiResult<VulnerabilityExport> {
        let request = InventoryExportRequest {
            format: None,
            ..request.clone()
        };
        self.core()
            .get_auth_query(
                &format!("/organizations/{organization_id}/vulnerabilities"),
                &request,
            )
            .await
    }

    pub async fn organization_vulnerability_policy(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<Option<VulnerabilityPolicy>> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/vulnerability-policy"
            ))
            .await
    }

    pub async fn organization_vulnerability_policy_set(
        &self,
        organization_id: &Uuid,
        request: &VulnerabilityPolicyRequest,
    ) -> ApiResult<VulnerabilityPolicy> {
        self.core()
            .put_auth(
                &format!("/organizations/{organization_id}/vulnerability-policy"),
                request,
            )
            .await
    }

    pub async fn organization_vulnerability_policy_remove(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<()> {
        self.core()
            .delete_auth_no_content(&format!(
                "/organizations/{organization_id}/vulnerability-policy"
            ))
            .await
    }

    pub async fn vulnerability_sources(&self) -> ApiResult<VulnerabilitySourceList> {
        self.core().get_auth("/vulnerability-sources").await
    }

    pub async fn organization_vex_statements(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<VexStatementList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/vex"))
            .await
    }

    pub async fn organization_vex_create(
        &self,
        organization_id: &Uuid,
        request: &NewVexStatementRequest,
    ) -> ApiResult<VexStatement> {
        self.core()
            .post_auth(&format!("/organizations/{organization_id}/vex"), request)
            .await
    }

    pub async fn organization_vex_revoke(
        &self,
        organization_id: &Uuid,
        statement_id: &Uuid,
    ) -> ApiResult<VexStatement> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/vex/{statement_id}/revoke"),
                &(),
            )
            .await
    }

    pub async fn organization_vex_export(&self, organization_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_auth_text(&format!(
                "/organizations/{organization_id}/vex.openvex.json"
            ))
            .await
    }

    pub async fn organization_inventory_flag(
        &self,
        organization_id: &Uuid,
        request: &NewComplianceFlagRequest,
    ) -> ApiResult<ComplianceFlag> {
        self.core()
            .post_auth(
                &format!("/organizations/{organization_id}/compliance-flags"),
                request,
            )
            .await
    }

    pub async fn organization_inventory_flags(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<ComplianceFlagList> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/compliance-flags"
            ))
            .await
    }

    pub async fn organization_inventory_unflag(
        &self,
        organization_id: &Uuid,
        flag_id: &Uuid,
    ) -> ApiResult<ComplianceFlag> {
        self.core()
            .delete_auth(
                &format!("/organizations/{organization_id}/compliance-flags/{flag_id}"),
                None::<()>.as_ref(),
            )
            .await
    }

    pub async fn organization_inventory_flag_incident(
        &self,
        organization_id: &Uuid,
        flag_id: &Uuid,
    ) -> ApiResult<ComplianceFlagIncident> {
        self.core()
            .get_auth(&format!(
                "/organizations/{organization_id}/compliance-flags/{flag_id}/incident"
            ))
            .await
    }
}
