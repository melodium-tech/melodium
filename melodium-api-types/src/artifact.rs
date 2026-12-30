//! Artifacts of runs: their access, retention, evidence kinds, files, copies and downloads.

use crate::{DateTime, StorageRequest, Uuid};
use serde::{Deserialize, Serialize};

/// Who reads an artifact, independently of its run: a public run can hold private artifacts, a
/// private run can share a public one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactAccess {
    /// Members of the organization, and its runs.
    Organization,
    /// Anyone, without an account.
    Public,
}

/// How long an artifact is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactRetention {
    /// Days from the push, or from the change when updating, up to 36,500.
    Days(u32),
    /// Until this date.
    Until(DateTime),
    /// Kept until deleted.
    Never,
}

/// Where an artifact stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactState {
    /// Being uploaded: invisible at its addresses.
    Pending,
    /// Every file uploaded: readable at its addresses.
    Complete,
    /// Deleted or expired.
    Deleted,
}

/// What evidence an artifact is, about the software a run builds. Evidence is always locked, and
/// kept at least as long as the run's compliance records, whatever its retention says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactEvidence {
    /// A software bill of materials: each file CycloneDX or SPDX JSON, checked at completion.
    Sbom,
    /// A report of vulnerabilities.
    VulnerabilityReport,
    /// A report of tests.
    TestReport,
    /// A report of licenses.
    LicenseReport,
    /// Another kind of evidence.
    Other,
    /// Exceptions to vulnerability findings ("not affected, because..."): each file OpenVEX JSON,
    /// or CycloneDX JSON whose `vulnerabilities` carry an `analysis` state, checked at
    /// completion. Applied when the run asks for its SBOM's vulnerabilities (#192).
    Vex,
}

/// An artifact a run declares, for `run_artifact_push`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactPushRequest {
    /// Letters, digits, `_`, `.` and `-`, unique in the run.
    pub name: String,
    /// The path of the file shown in the run display, making the artifact a render: one of the
    /// files uploaded, checked at completion.
    #[serde(default)]
    pub entrypoint: Option<String>,
    /// `organization` when absent.
    #[serde(default)]
    pub access: Option<ArtifactAccess>,
    /// The plan's retention, three months at least, when absent.
    #[serde(default)]
    pub retention: Option<ArtifactRetention>,
    /// Never deleted before it expires, its expiry only pushed back, even by an Admin. For good.
    #[serde(default)]
    pub lock: bool,
    /// Makes the artifact evidence: locked whatever `lock` says, and kept at least as long as the
    /// run's compliance records.
    #[serde(default)]
    pub evidence: Option<ArtifactEvidence>,
}

/// The artifact pushed, pending: upload each file through an upload session with
/// `StorageUploadPurpose::ArtifactFile`, then complete the artifact.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactPushResponse {
    /// The id of the artifact.
    pub artifact_id: Uuid,
}

/// A file of an artifact.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactFile {
    /// Its path in the artifact.
    pub path: String,
    /// Its size, in bytes.
    pub size: u64,
    /// Its SHA-256, absent until uploaded.
    pub sha256: Option<String>,
    /// Its media type.
    pub media_type: String,
}

/// An artifact of a run: files it pushed, kept for a time, at stable addresses.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Artifact {
    /// The id of the artifact.
    pub id: Uuid,
    /// Its run.
    pub run_id: Uuid,
    /// Its organization.
    pub organization_id: Uuid,
    /// Its name, unique in the run.
    pub name: String,
    /// The file shown when it is a render, absent otherwise.
    pub entrypoint: Option<String>,
    /// Who may read it.
    pub access: ArtifactAccess,
    /// None: kept until deleted.
    pub expire_date: Option<DateTime>,
    /// When it was locked, absent when it is not.
    pub locked_date: Option<DateTime>,
    /// What evidence it is, if it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<ArtifactEvidence>,
    /// Where it stands.
    pub state: ArtifactState,
    /// When it was pushed.
    pub created_date: DateTime,
    /// Its files.
    pub files: Vec<ArtifactFile>,
    /// Where it is kept, for members: one entry per storage backend holding its files.
    #[serde(default)]
    pub copies: Vec<ArtifactCopy>,
}

/// Where the copy of an artifact on one storage stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactCopyState {
    /// Every file is there.
    Complete,
    /// Being copied.
    Pending,
    /// Copying gave up until the backend's next manual check passes.
    Failed,
}

/// A copy of an artifact on one storage.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactCopy {
    /// The storage.
    pub backend_id: Uuid,
    /// `Cadence.CI` for the managed bucket.
    pub backend_name: String,
    /// Where the copy stands.
    pub state: ArtifactCopyState,
}

/// A file of an artifact, with where to download it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactFileDownload {
    /// Its path in the artifact.
    pub path: String,
    /// Its size, in bytes.
    pub size: u64,
    /// Its SHA-256, absent when unknown.
    pub sha256: Option<String>,
    /// Its media type.
    pub media_type: String,
    /// The request that downloads it, presigned for a time.
    pub download: StorageRequest,
}

/// What the stable address of an artifact of several files answers: no archive is built on the
/// server, each file has its own download.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactDownload {
    /// The artifact.
    pub artifact: Artifact,
    /// Its files, each with its download.
    pub files: Vec<ArtifactFileDownload>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_is_optional() {
        let request: ArtifactPushRequest = serde_json::from_str(r#"{"name":"bom"}"#).unwrap();
        assert!(request.evidence.is_none() && !request.lock);
        let request: ArtifactPushRequest =
            serde_json::from_str(r#"{"name":"scan","evidence":"vulnerability_report"}"#).unwrap();
        assert_eq!(
            request.evidence,
            Some(ArtifactEvidence::VulnerabilityReport)
        );
        assert!(
            serde_json::from_str::<ArtifactPushRequest>(r#"{"name":"x","evidence":"photo"}"#)
                .is_err()
        );
    }
}
