//! The calls the engine makes: starting and following a run, its reports, secrets and identity
//! tokens, caches and uploads, artifacts and the matching of SBOMs against vulnerabilities.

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
    /// Makes a client of the API at `base_url`, without a token.
    ///
    /// The address of the API is `https://api.melodium.tech/0.1`. Calls that need a token fail with
    /// [`ApiError::NotAuthenticated`](crate::ApiError::NotAuthenticated) until
    /// [`Api::set_token`] gives one.
    pub fn new(http_client: HttpClient, base_url: &str) -> Self {
        Self {
            core: Core::new(http_client, base_url),
        }
    }

    /// Gives the HTTP exchange of the client, on which the clients of the other services are built.
    pub fn core(&self) -> &Core {
        &self.core
    }

    /// Gives the client the token its calls authenticate with, replacing the one it had.
    ///
    /// Nothing is checked until a call uses it.
    pub async fn set_token(&self, token: &str) -> ApiResult<()> {
        self.core.set_token(token.to_string())
    }

    /// Drops the token of the client.
    ///
    /// Calls that need one fail with
    /// [`ApiError::NotAuthenticated`](crate::ApiError::NotAuthenticated) from then on.
    pub async fn unset_token(&self) -> ApiResult<()> {
        match self.core.token.write() {
            Ok(mut stored_token) => *stored_token = None,
            Err(err) => *err.into_inner() = None,
        }
        Ok(())
    }

    /// Starts a run, reported by the engine itself or distributed to a machine of its own.
    ///
    /// With `organization_id`, the token is the session of a member of that organization; without
    /// it, a run token, or the machine token of a run, starts the run in their organization (403
    /// otherwise). A distributed run gets a machine, which may cost on the organization's provider
    /// account; follow it with [`Api::execution_run_access`]. Refused with 400 when the parent run
    /// is unknown to the API (the program starting it must report itself, `--api-report`), with 403
    /// when the parent or the group belongs to another organization, and with 422 when the run
    /// would be public and the engine's version does not keep secret values out of its reports.
    pub async fn execution_run_start(
        &self,
        run: &ExecutionRunRequest,
    ) -> ApiResult<ExecutionRunResponse> {
        self.core.post_auth("/execution/run/start", run).await
    }

    /// Tells how to reach the machine of a distributed run, or why the run did not start.
    ///
    /// With a run token of the run's organization (403 otherwise). `None` while the machine is not
    /// ready: ask again later. The errors of the run come back when it could not be scheduled or
    /// has finished.
    pub async fn execution_run_access(
        &self,
        run_id: &Uuid,
    ) -> ApiResult<Option<ExecutionRunDistributionResponse>> {
        self.core
            .get_auth_unless_accepted(&format!("/execution/run/{run_id}/access"))
            .await
    }

    /// Tells the API that a run reported by the engine itself is launched.
    ///
    /// With a run token of the run's organization, or the session of one of its members (403
    /// otherwise).
    pub async fn execution_run_launched(
        &self,
        run: &ExecutionRunLocalLaunched,
    ) -> ApiResult<ApiResponse> {
        self.core.post_auth("/execution/run/launched", run).await
    }

    /// Tells the API that a run reported by the engine itself has ended, with its result.
    ///
    /// With a run token of the run's organization, or the session of one of its members (403
    /// otherwise).
    pub async fn execution_run_ended(&self, run: &ExecutionRunLocalEnd) -> ApiResult<ApiResponse> {
        self.core.post_auth("/execution/run/ended", run).await
    }

    /// Asks where the engine pushes the logs and the debug events of a run.
    ///
    /// With the machine token of the run, or a run token of its organization (403 otherwise).
    pub async fn execution_report_request(
        &self,
        params: &ExecutionReportingRequest,
    ) -> ApiResult<ExecutionReporting> {
        self.core
            .post_auth("/execution/report/request", params)
            .await
    }

    /// Tells the API how many log chunks of a run the engine pushed so far.
    ///
    /// With the machine token of the run, the session of a member of its organization, or a run
    /// token of that organization.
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

    /// Tells the API how many debug event chunks of a run the engine pushed so far.
    ///
    /// With the machine token of the run, the session of a member of its organization, or a run
    /// token of that organization.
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

    /// Reports the program a run executes, with its entrypoint and parameters.
    ///
    /// With the machine token of the run, the session of a member of its organization, or a run
    /// token of it (403 otherwise). `run_id` and `group_id` of `details` must be the run's (403
    /// otherwise). It is given once: 409 when the run already has them.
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

    /// Posts a batch of usage samples of one scope of a run, sampled on its machine.
    ///
    /// With the machine token of the run, a run token of its organization, or the session of one of
    /// its members (403 otherwise). A batch holds 1 to 100 samples dated within the run's life, a
    /// run has at most 10 scopes, and a scope posts about once every 10 seconds (429 past that). A
    /// sample already stored for a date is kept as it was; a refused report gives 400.
    pub async fn report_run_metrics(&self, report: &RunMetricsReport) -> ApiResult<ApiResponse> {
        self.core
            .post_auth(
                &format!("/execution/report/run/{}/metrics", report.run_id),
                report,
            )
            .await
    }

    /// Reads the latest value of a secret of its organization from inside a run, as written.
    ///
    /// Only with the machine token of the run, while it runs. Refused with 403 when the run ended
    /// or the rules of the organization refuse it (with the reason), with 404 when there is no such
    /// secret or no value, with 429 past 300 reads and writes a minute for the run, and with 503
    /// when secrets are not available on this server.
    pub async fn run_secret(&self, run_id: &Uuid, name: &str) -> ApiResult<Vec<u8>> {
        self.core.get_auth_bytes(&secret_path(run_id, name)?).await
    }

    /// Writes a secret of its organization from inside a run, creating the secret if needed.
    ///
    /// Only with the machine token of the run, while it runs. A rule with `runs_can_write` must
    /// match, public runs never write, and platform secrets are refused (403, with the reason). The
    /// value is at most 64 KiB and not empty (400 otherwise, as when the plan allows no more
    /// secrets). Refused with 409 when someone created the secret meanwhile, which may be tried
    /// again, and with 429 or 503 as [`Api::run_secret`].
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

    /// Gives a short-lived identity token of a run, for clouds and stores that trust it.
    ///
    /// Only with the machine token of the run, while it runs (403 otherwise). Clouds and stores
    /// trust it through federation. The token is for `audience`, such as `sts.amazonaws.com`, and
    /// its `sub` is `organization:<id>`, followed by `:public` for a public run. Refused with 400
    /// without a valid audience, and with 503 when this server has no signing key.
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

    /// Asks which version of a cache to restore for a run, and where to download it.
    ///
    /// Only with the machine token of the run, while it runs (403 otherwise). The run gets the
    /// current version of the cache among those of its kind (public or not) and scope, then among
    /// the scopes readable without one for a run without a scope. Every restore is recorded on the
    /// run, misses included. Refused with 400 for an invalid name, and with 503 when storage is
    /// unavailable.
    pub async fn run_cache_restore(
        &self,
        run_id: &Uuid,
        request: &CacheRestoreRequest,
    ) -> ApiResult<CacheRestoreResponse> {
        self.core
            .post_auth(&format!("/execution/run/{run_id}/cache/restore"), request)
            .await
    }

    /// Opens an upload session to run storage, for a cache version or a file of an artifact.
    ///
    /// Only with the machine token of the run, while it runs (403 otherwise). With a `size` up to
    /// 64 MiB the answer is a single presigned `PUT`; otherwise parts come from
    /// [`Api::run_storage_upload_parts`]. Refused with 400 for an invalid purpose, media type or
    /// size, with 409 when the purpose refuses it, such as an artifact path already opened, with
    /// 503 when storage is unavailable, and with 507 when the organization's storage is full even
    /// without its caches.
    pub async fn run_storage_upload_open(
        &self,
        run_id: &Uuid,
        request: &StorageUploadOpen,
    ) -> ApiResult<StorageUploadStart> {
        self.core
            .post_auth(&format!("/execution/run/{run_id}/storage/uploads"), request)
            .await
    }

    /// Presigns a batch of parts of an upload session, reserving their bytes.
    ///
    /// Only with the machine token of the run, while it runs, for an upload it opened (403
    /// otherwise). Parts are asked in order (400 otherwise). Refused with 507 when the
    /// organization's storage is full even without its caches: abort the upload then.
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

    /// Completes an upload session once uploaded, and tells what its purpose made of it.
    ///
    /// Only with the machine token of the run, while it runs, for an upload it opened (403
    /// otherwise). The API checks what storage holds: an invalid digest, missing parts, nothing
    /// uploaded or more than reserved is refused (400), and so is another size than storage holds,
    /// which also deletes the upload: open another one. Completing again with the same digest gives
    /// the same answer.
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

    /// Aborts an upload session: nothing it uploaded stays, and its reservation is released.
    ///
    /// Only with the machine token of the run, while it runs, for an upload it opened (403
    /// otherwise). Aborting again is fine; a completed upload is refused (400).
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

    /// Declares an artifact of a run, pending until its files are uploaded and it is completed.
    ///
    /// Only with the machine token of the run, while it runs (403 otherwise). Upload each file
    /// through [`Api::run_storage_upload_open`] with the artifact file as purpose, then call
    /// [`Api::run_artifact_complete`]. The artifact stays invisible until then, and is abandoned
    /// after a day. An evidence artifact is locked, and kept at least as long as the run's
    /// compliance records. Refused with 400 for an invalid or reserved name (`provenance`) or
    /// retention, or a run outside any group, and with 409 when the run already has an artifact of
    /// that name.
    pub async fn run_artifact_push(
        &self,
        run_id: &Uuid,
        request: &ArtifactPushRequest,
    ) -> ApiResult<ArtifactPushResponse> {
        self.core
            .post_auth(&format!("/execution/run/{run_id}/artifacts"), request)
            .await
    }

    /// Completes an artifact once every file opened for it is uploaded, which makes it visible.
    ///
    /// Only with the machine token of the run, while it runs (403 otherwise). Completing again is
    /// fine. Refused with 400 when there is no file, a file is not completed yet, the entrypoint is
    /// not one of the files, a render is over its size limit, or an `sbom` file is not CycloneDX or
    /// SPDX JSON, and with 503 when storage is unavailable.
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

    /// Matches an SBOM of a run against known vulnerabilities, and gives a CycloneDX JSON report.
    ///
    /// Only with the machine token of the run, while it runs (403 otherwise). The SBOM is a
    /// complete `sbom` evidence file of the run, and its `vex` evidence files given apply, then the
    /// organization's VEX statements, which prevail. The report is kept as a compliance record of
    /// the run and listed in its provenance, so the run cannot forge it. Refused with 400 for a
    /// file that is not such evidence or whose SHA-256 does not match, with 429 past 60 matches a
    /// minute for the organization, and with 503 when the platform cannot answer for now.
    pub async fn run_vulnerabilities(
        &self,
        run_id: &Uuid,
        request: &VulnerabilityMatchRequest,
    ) -> ApiResult<String> {
        self.core
            .post_auth_text(&format!("/execution/run/{run_id}/vulnerabilities"), request)
            .await
    }

    /// Builds the full address of an artifact of a run, or of one of its files, without a call.
    ///
    /// The name and the path are percent-encoded segment by segment.
    pub fn artifact_address(
        &self,
        run_id: &Uuid,
        name: &str,
        path: Option<&str>,
    ) -> ApiResult<String> {
        let address = artifact_path(run_id, name, path)?;
        Ok(self.core.url(&address)?.into())
    }

    /// Gives an artifact of a run with a download link for each of its files.
    ///
    /// Public artifacts need no token. Refused with 404 when the artifact does not exist or the
    /// caller may not read it, and with 410 when it expired or was deleted.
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
