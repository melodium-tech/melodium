//! The software supply chain of runs: their environment inventory, the vulnerabilities of their
//! SBOMs, the vulnerability policy and VEX statements of an organization, and compliance flags on
//! images and engine builds.

use crate::Api;
use melodium_api_client::ApiResult;
use melodium_service_api_types::*;

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    /// Gives the environment inventory of a run: machines, engine, container images and evidence.
    ///
    /// Admins and Operators of the run's organization, and core staff (403 otherwise). Download
    /// links to its `inventory.json` and provenance are valid for an hour. A run without compliance
    /// records gives 404 to core staff and 403 to others, which tells nothing about runs they may
    /// not read.
    pub async fn run_inventory(&self, run_id: &Uuid) -> ApiResult<RunInventory> {
        self.core()
            .get_auth(&format!("/runs/{run_id}/inventory"))
            .await
    }

    /// Exports the inventories of the runs of an organization recorded over a range of dates.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). The range is that
    /// of the dates the runs' records were written, at most 366 days (400 otherwise, and when `to`
    /// is not after `from`), oldest runs first, 5,000 runs at most, which `truncated` tells.
    /// Download links are valid for an hour. `request.format` is ignored: this method reads the
    /// JSON form.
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

    /// Finds the runs of an organization that used a container image, machine image or engine.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). `request` names
    /// exactly one of a container image `digest`, a machine `image` (the provider's resolved id) or
    /// an `engine` (its SHA-256), 400 otherwise. Runs come newest first, 1,000 at most, which
    /// `truncated` tells.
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

    /// Lists the vulnerability findings of the SBOMs of a run, the highest severity first, by page.
    ///
    /// Admins and Operators of the run's organization, and core staff (403 otherwise). Findings
    /// come from the latest scan of each SBOM, of the run's environment and its evidence, or of
    /// `sbom` only, with the organization's VEX statements applied: a suppressed finding stays,
    /// with its statement. A run without compliance records gives 404 to core staff and 403 to
    /// others.
    pub async fn run_findings(
        &self,
        run_id: &Uuid,
        request: &InventoryFindingsRequest,
    ) -> ApiResult<InventoryFindingPage> {
        self.core()
            .get_auth_query(&format!("/runs/{run_id}/vulnerabilities"), request)
            .await
    }

    /// Lists the runs of an organization that a vulnerability concerns, newest first.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). It gives the runs
    /// that used an SBOM whose latest scan found the vulnerability, and those refused because of
    /// it, 1,000 of each at most. A malformed vulnerability id is refused (400).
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

    /// Exports the vulnerability findings of the runs of an organization over a range of dates.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). Same range and
    /// limits as [`Api::organization_inventory_export`]: 366 days, 5,000 runs, `truncated` beyond.
    /// `request.format` is ignored: this method reads the JSON form.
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

    /// Gives the vulnerability policy of an organization, `None` when it has none.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise).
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

    /// Sets the vulnerability policy of an organization, replacing the previous one.
    ///
    /// Admins of the organization only (403 otherwise). Findings matching the policy in the images
    /// its runs use either flag the image, so that runs on it are refused at launch, or are
    /// notified to its Admins. It applies from the next scan of each SBOM, at the latest the next
    /// daily rematch. `grace_days` is at most 365 (400 otherwise). The change is recorded in the
    /// audit events.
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

    /// Removes the vulnerability policy of an organization, lifting the flags it raised.
    ///
    /// Admins of the organization only (403 otherwise). The removal is recorded in the audit
    /// events.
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

    /// Lists the sources of vulnerability data and their terms, for attribution.
    ///
    /// Any signed-in user.
    pub async fn vulnerability_sources(&self) -> ApiResult<VulnerabilitySourceList> {
        self.core().get_auth("/vulnerability-sources").await
    }

    /// Lists the VEX statements of an organization, newest first, revoked and expired ones too.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise).
    pub async fn organization_vex_statements(
        &self,
        organization_id: &Uuid,
    ) -> ApiResult<VexStatementList> {
        self.core()
            .get_auth(&format!("/organizations/{organization_id}/vex"))
            .await
    }

    /// States a VEX statement for an organization, an exception to vulnerability findings.
    ///
    /// Admins of the organization only (403 otherwise). From the next match of any of its SBOMs, a
    /// finding of `vulnerability_id` in `product` takes the statement's status; `not_affected` and
    /// `fixed` suppress it. A malformed statement is refused (400), with one message per problem.
    /// The statement is recorded in the audit events.
    pub async fn organization_vex_create(
        &self,
        organization_id: &Uuid,
        request: &NewVexStatementRequest,
    ) -> ApiResult<VexStatement> {
        self.core()
            .post_auth(&format!("/organizations/{organization_id}/vex"), request)
            .await
    }

    /// Revokes a VEX statement of an organization, which stops applying at the next match.
    ///
    /// Admins of the organization only (403 otherwise). The statement stays listed, and revoking it
    /// again changes nothing. A statement that is not the organization's is refused (404). The
    /// revocation is recorded in the audit events.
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

    /// Exports the live VEX statements of an organization as one OpenVEX document, to publish.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). The document is
    /// authored by the organization's name, and is given as written.
    pub async fn organization_vex_export(&self, organization_id: &Uuid) -> ApiResult<String> {
        self.core()
            .get_auth_text(&format!(
                "/organizations/{organization_id}/vex.openvex.json"
            ))
            .await
    }

    /// Flags a container image, machine image or engine build as compromised for an organization.
    ///
    /// Admins of the organization only (403 otherwise). The organization's runs whose machine
    /// reports it are refused before their engine starts, with `reason` in their errors. Refused
    /// with 400 for a malformed value or reason, and with 409 when the organization flagged it
    /// already. The flag is recorded in the audit events.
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

    /// Lists the compliance flags that apply to an organization, newest first.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise). They are the
    /// organization's own flags and those core staff set for everyone, removed ones included.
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

    /// Removes a compliance flag of an organization, so that its runs are no longer refused for it.
    ///
    /// Admins of the organization only (403 otherwise), for the organization's own flags only (403
    /// for another one). Removing it again changes nothing. The answer is the flag as removed, and
    /// the removal is recorded in the audit events.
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

    /// Lists the runs of an organization that a compliance flag concerns, newest first.
    ///
    /// Admins and Operators of the organization, and core staff (403 otherwise), for the
    /// organization's own flags and those for everyone. It gives the runs that used what the flag
    /// names and ran it, and those it refused.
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
