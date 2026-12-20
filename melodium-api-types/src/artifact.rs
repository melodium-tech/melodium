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
    Until(DateTime),
    /// Kept until deleted.
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactState {
    /// Being uploaded: invisible at its addresses.
    Pending,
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
    VulnerabilityReport,
    TestReport,
    LicenseReport,
    Other,
    /// Exceptions to vulnerability findings ("not affected, because..."): each file OpenVEX JSON,
    /// or CycloneDX JSON whose `vulnerabilities` carry an `analysis` state, checked at
    /// completion. Applied when the run asks for its SBOM's vulnerabilities (#192).
    Vex,
}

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
    pub artifact_id: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactFile {
    pub path: String,
    pub size: u64,
    pub sha256: Option<String>,
    pub media_type: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Artifact {
    pub id: Uuid,
    pub run_id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub entrypoint: Option<String>,
    pub access: ArtifactAccess,
    /// None: kept until deleted.
    pub expire_date: Option<DateTime>,
    pub locked_date: Option<DateTime>,
    /// What evidence it is, if it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<ArtifactEvidence>,
    pub state: ArtifactState,
    pub created_date: DateTime,
    pub files: Vec<ArtifactFile>,
    /// Where it is kept, for members: one entry per storage backend holding its files.
    #[serde(default)]
    pub copies: Vec<ArtifactCopy>,
}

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

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactCopy {
    pub backend_id: Uuid,
    /// `Cadence.CI` for the managed bucket.
    pub backend_name: String,
    pub state: ArtifactCopyState,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactFileDownload {
    pub path: String,
    pub size: u64,
    pub sha256: Option<String>,
    pub media_type: String,
    pub download: StorageRequest,
}

/// What the stable address of an artifact of several files answers: no archive is built on the
/// server, each file has its own download.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactDownload {
    pub artifact: Artifact,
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
