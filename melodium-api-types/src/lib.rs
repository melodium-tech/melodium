#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod api;
mod arch;
mod artifact;
mod cache;
mod gpu;
mod identity;
mod metrics;
mod run;
mod secret;
mod service_mode;
mod source;
mod storage;
mod system;
mod vulnerability;

pub use api::ApiResponse;
pub use arch::Arch;
pub use artifact::{
    Artifact, ArtifactAccess, ArtifactCopy, ArtifactCopyState, ArtifactDownload, ArtifactEvidence,
    ArtifactFile, ArtifactFileDownload, ArtifactPushRequest, ArtifactPushResponse,
    ArtifactRetention, ArtifactState,
};
pub use cache::{CacheRestoreRequest, CacheRestoreResponse};
pub use gpu::Gpu;
pub use identity::{IdTokenRequest, IdTokenResponse};
pub use metrics::{MetricCapacity, MetricSample, RunMetricsReport};
pub use run::{
    ExecutionReporting, ExecutionReportingChunks, ExecutionReportingProgramDetails,
    ExecutionReportingPushSpecs, ExecutionReportingRequest, ExecutionRunContainerRequest,
    ExecutionRunDistributionAccess, ExecutionRunDistributionResponse, ExecutionRunLocalEnd,
    ExecutionRunLocalLaunched, ExecutionRunLocalWarning, ExecutionRunModeRequest,
    ExecutionRunRequest, ExecutionRunRequestConfig, ExecutionRunResponse, ExecutionRunResult,
    ExecutionRunServiceContainerRequest, ExecutionRunVolume, ExecutionRunVolumeMount,
};
pub use secret::SecretVersionInfo;
pub use service_mode::ServiceMode;
pub use source::{Source, SourceOrigin};
pub use storage::{
    HttpMethod, StorageParts, StoragePartsRequest, StoragePresignedPart, StorageRequest,
    StorageUpload, StorageUploadCompleted, StorageUploadCompletion, StorageUploadMode,
    StorageUploadOpen, StorageUploadPurpose, StorageUploadStart, StorageUploadedPart,
};
pub use system::{Os, OsFamily, System, SystemRequest};
pub use uuid::Uuid;
pub use vulnerability::{EvidenceFileReference, VulnerabilityMatchRequest};

use chrono::{DateTime as ChronoDateTime, Utc};
/// A date and time, always in UTC.
pub type DateTime = ChronoDateTime<Utc>;

#[cfg(test)]
mod unknown_values {
    use super::*;

    /// A value from a newer API reads as `Unknown`, not as an error.
    #[test]
    fn an_unknown_string_reads_as_unknown() {
        let read: ServiceMode =
            serde_json::from_value(serde_json::Value::from("not a name")).unwrap();
        assert_eq!(read, ServiceMode::Unknown);
    }
}
