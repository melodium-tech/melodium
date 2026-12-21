use crate::{core::Core, ApiResult, HttpClient};
use melodium_api_types::*;
use reqwest::Url;

/// The calls the engine makes to the API of Cadence.CI.
///
/// Clients for the other services of the API are built on [`Core`], through [`Api::core`].
#[derive(Debug)]
pub struct Api {
    core: Core,
}

#[cfg_attr(feature = "web", melodium_api_web_macro::web_api(export = "Api"))]
impl Api {
    pub fn new(http_client: HttpClient, base_url: &str) -> Self {
        Self {
            core: Core::new(http_client, base_url),
        }
    }

    pub fn core(&self) -> &Core {
        &self.core
    }

    pub async fn set_token(&self, token: &str) -> ApiResult<()> {
        self.core.set_token(token.to_string())
    }

    pub async fn unset_token(&self) -> ApiResult<()> {
        match self.core.token.write() {
            Ok(mut stored_token) => *stored_token = None,
            Err(err) => *err.into_inner() = None,
        }
        Ok(())
    }

    /// Starts a run, locally reported or distributed.
    pub async fn execution_run_start(
        &self,
        run: &ExecutionRunRequest,
    ) -> ApiResult<ExecutionRunResponse> {
        self.core.post_auth("/execution/run/start", run).await
    }

    /// How to reach the machine of a distributed run. Nothing while the machine is not ready:
    /// ask again later.
    pub async fn execution_run_access(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<Option<ExecutionRunDistributionResponse>> {
        self.core
            .get_auth_unless_accepted(&format!("/execution/run/{run_id}/access"))
            .await
    }

    /// Tells that a run reported by the engine itself is launched.
    pub async fn execution_run_launched(
        &self,
        run: &ExecutionRunLocalLaunched,
    ) -> ApiResult<ApiResponse> {
        self.core.post_auth("/execution/run/launched", run).await
    }

    /// Tells that a run reported by the engine itself has ended.
    pub async fn execution_run_ended(&self, run: &ExecutionRunLocalEnd) -> ApiResult<ApiResponse> {
        self.core.post_auth("/execution/run/ended", run).await
    }

    /// Where the engine pushes the logs and the debug events of a run.
    pub async fn execution_report_request(
        &self,
        params: &ExecutionReportingRequest,
    ) -> ApiResult<ExecutionReporting> {
        self.core
            .post_auth("/execution/report/request", params)
            .await
    }

    pub async fn execution_report_update_run_logs_chunks(
        &self,
        run_id: &Uuid,
        params: &ExecutionReportingChunks,
    ) -> ApiResult<ApiResponse> {
        self.core
            .post_auth(
                &format!("/execution/report/run/{run_id}/logs/chunks"),
                params,
            )
            .await
    }

    pub async fn execution_report_update_run_debug_chunks(
        &self,
        run_id: &Uuid,
        params: &ExecutionReportingChunks,
    ) -> ApiResult<ApiResponse> {
        self.core
            .post_auth(
                &format!("/execution/report/run/{run_id}/debug/chunks"),
                params,
            )
            .await
    }

    /// The program the run executes, with its entrypoint and parameters.
    pub async fn execution_report_run_program_details(
        &self,
        run_id: &Uuid,
        details: &ExecutionReportingProgramDetails,
    ) -> ApiResult<ApiResponse> {
        self.core
            .post_auth(
                &format!("/execution/report/run/{run_id}/program/details"),
                details,
            )
            .await
    }

    /// What the machine of a run consumed, sampled.
    pub async fn report_run_metrics(&self, report: &RunMetricsReport) -> ApiResult<ApiResponse> {
        self.core
            .post_auth(
                &format!("/execution/report/run/{}/metrics", report.run_id),
                report,
            )
            .await
    }

    /// The value of a secret of the run's organization, as written. Only with the token of the
    /// machine executing the run.
    pub async fn run_secret(&self, run_id: &Uuid, name: &str) -> ApiResult<Vec<u8>> {
        self.core.get_auth_bytes(&secret_path(run_id, name)?).await
    }

    /// Writes a secret of the run's organization. Only with the token of the machine executing
    /// the run.
    pub async fn run_store_secret(
        &self,
        run_id: &Uuid,
        name: &str,
        value: Vec<u8>,
    ) -> ApiResult<SecretVersionInfo> {
        self.core
            .put_auth_bytes(&secret_path(run_id, name)?, value)
            .await
    }

    /// A short-lived identity token of the run for `audience`, that clouds and stores trust
    /// through federation.
    pub async fn run_id_token(&self, run_id: &Uuid, audience: &str) -> ApiResult<IdTokenResponse> {
        self.core
            .get_auth_query(
                &format!("/execution/run/{run_id}/id-token"),
                &IdTokenRequest {
                    audience: audience.to_string(),
                },
            )
            .await
    }

    /// Asks which cache to restore, and from where.
    pub async fn run_cache_restore(
        &self,
        run_id: &Uuid,
        request: &CacheRestoreRequest,
    ) -> ApiResult<CacheRestoreResponse> {
        self.core
            .post_auth(&format!("/execution/run/{run_id}/cache/restore"), request)
            .await
    }

    /// Opens an upload session to run storage.
    pub async fn run_storage_upload_open(
        &self,
        run_id: &Uuid,
        request: &StorageUploadOpen,
    ) -> ApiResult<StorageUploadStart> {
        self.core
            .post_auth(&format!("/execution/run/{run_id}/storage/uploads"), request)
            .await
    }

    /// Presigned addresses for parts of an upload.
    pub async fn run_storage_upload_parts(
        &self,
        run_id: &Uuid,
        upload_id: &Uuid,
        request: &StoragePartsRequest,
    ) -> ApiResult<StorageParts> {
        self.core
            .post_auth(
                &format!("/execution/run/{run_id}/storage/uploads/{upload_id}/parts"),
                request,
            )
            .await
    }

    pub async fn run_storage_upload_complete(
        &self,
        run_id: &Uuid,
        upload_id: &Uuid,
        completion: &StorageUploadCompletion,
    ) -> ApiResult<StorageUploadCompleted> {
        self.core
            .post_auth(
                &format!("/execution/run/{run_id}/storage/uploads/{upload_id}/complete"),
                completion,
            )
            .await
    }

    pub async fn run_storage_upload_abort(
        &self,
        run_id: &Uuid,
        upload_id: &Uuid,
    ) -> ApiResult<ApiResponse> {
        self.core
            .post_auth(
                &format!("/execution/run/{run_id}/storage/uploads/{upload_id}/abort"),
                &(),
            )
            .await
    }

    /// Declares an artifact of the run, and where to upload its files.
    pub async fn run_artifact_push(
        &self,
        run_id: &Uuid,
        request: &ArtifactPushRequest,
    ) -> ApiResult<ArtifactPushResponse> {
        self.core
            .post_auth(&format!("/execution/run/{run_id}/artifacts"), request)
            .await
    }

    /// Tells that every file of the artifact is uploaded.
    pub async fn run_artifact_complete(
        &self,
        run_id: &Uuid,
        artifact_id: &Uuid,
    ) -> ApiResult<Artifact> {
        self.core
            .post_auth(
                &format!("/execution/run/{run_id}/artifacts/{artifact_id}/complete"),
                &(),
            )
            .await
    }

    /// Matches an SBOM, a file of an evidence artifact of the run, against known
    /// vulnerabilities, applying the VEX documents given. The answer is CycloneDX JSON, as
    /// written. `503` when the platform cannot answer for now.
    pub async fn run_vulnerabilities(
        &self,
        run_id: &Uuid,
        request: &VulnerabilityMatchRequest,
    ) -> ApiResult<String> {
        self.core
            .post_auth_text(&format!("/execution/run/{run_id}/vulnerabilities"), request)
            .await
    }

    /// The full address of an artifact, or of a file of it.
    pub fn artifact_address(
        &self,
        run_id: &Uuid,
        name: &str,
        path: Option<&str>,
    ) -> ApiResult<String> {
        let address = artifact_path(run_id, name, path)?;
        Ok(self.core.url(&address)?.into())
    }

    /// The artifact with a download link for each of its files. Public artifacts need no token.
    pub async fn artifact_manifest(
        &self,
        run_id: &Uuid,
        name: &str,
    ) -> ApiResult<ArtifactDownload> {
        let address = artifact_path(run_id, name, None)?;
        self.core
            .get_optional_auth(&format!("{address}?manifest"))
            .await
    }
}

/// `/execution/run/{run_id}/secret/{name}`, the name's segments percent-encoded.
fn secret_path(run_id: &Uuid, name: &str) -> ApiResult<String> {
    // Only there to encode the segments: its scheme and host are dropped.
    let mut url = Url::parse("http://secrets.invalid/execution/run")
        .map_err(crate::ApiError::UrlParseError)?;
    if let Ok(mut segments) = url.path_segments_mut() {
        segments
            .push(&run_id.to_string())
            .push("secret")
            .extend(name.split('/'));
    }
    Ok(url.path().to_string())
}

/// `/artifacts/{run_id}/{name}[/{path}]`, each segment percent-encoded.
fn artifact_path(run_id: &Uuid, name: &str, path: Option<&str>) -> ApiResult<String> {
    // Only there to encode the segments: its scheme and host are dropped.
    let mut url =
        Url::parse("http://artifacts.invalid/artifacts").map_err(crate::ApiError::UrlParseError)?;
    if let Ok(mut segments) = url.path_segments_mut() {
        segments.push(&run_id.to_string()).push(name);
        if let Some(path) = path {
            segments.extend(path.split('/'));
        }
    }
    Ok(url.path().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_names_keep_their_slashes_and_encode_the_rest() {
        let run = Uuid::nil();
        assert_eq!(
            secret_path(&run, "registry/example").unwrap(),
            format!("/execution/run/{run}/secret/registry/example")
        );
        assert_eq!(
            secret_path(&run, "a b/c?d").unwrap(),
            format!("/execution/run/{run}/secret/a%20b/c%3Fd")
        );
    }

    #[test]
    fn artifact_segments_are_encoded() {
        let run = Uuid::nil();
        assert_eq!(
            artifact_path(&run, "hexyl", Some("bin/hexyl")).unwrap(),
            format!("/artifacts/{run}/hexyl/bin/hexyl")
        );
        assert_eq!(
            artifact_path(&run, "a/b", None).unwrap(),
            format!("/artifacts/{run}/a%2Fb")
        );
    }
}
