//! Listing the artifacts of an organization across its runs.

use crate::{Artifact, ArtifactAccess, ArtifactState, DateTime};
use serde::{Deserialize, Serialize};

/// Which artifacts to list, and which page of them. Every filter is optional and they add up.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationArtifactListRequest {
    /// Artifacts to skip.
    #[serde(default)]
    pub offset: Option<u32>,
    /// At most 500, 100 when absent.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Only artifacts created at or before this date.
    #[serde(default)]
    pub before: Option<DateTime>,
    /// Only artifacts whose name starts with this.
    #[serde(default)]
    pub name_prefix: Option<String>,
    /// Pending and complete artifacts when absent. `deleted` lists the deleted and expired ones.
    #[serde(default)]
    pub state: Option<ArtifactState>,
    /// Only artifacts with this access.
    #[serde(default)]
    pub access: Option<ArtifactAccess>,
    /// `true` for locked artifacts only, `false` for the others.
    #[serde(default)]
    pub locked: Option<bool>,
    /// `true` for evidence only, `false` for the others.
    #[serde(default)]
    pub evidence: Option<bool>,
}

/// Artifacts of an organization, with the count and size of all that match
/// (`organization_artifacts`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationArtifactList {
    /// Newest first, each with its files and where it is kept.
    pub artifacts: Vec<Artifact>,
    /// Artifacts matching the filters, all pages together.
    pub total_count: u64,
    /// Bytes of the files of those artifacts, as recorded when they were uploaded.
    pub total_size: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArtifactAccess, ArtifactState};

    #[test]
    fn request_filters_are_optional() {
        let request: OrganizationArtifactListRequest = serde_json::from_str("{}").unwrap();
        assert!(request.state.is_none() && request.locked.is_none());

        let request: OrganizationArtifactListRequest = serde_json::from_str(
            r#"{"limit":20,"name_prefix":"report","state":"deleted","access":"public","locked":true,"evidence":true}"#,
        )
        .unwrap();
        assert_eq!(request.state, Some(ArtifactState::Deleted));
        assert_eq!(request.access, Some(ArtifactAccess::Public));
        assert_eq!(request.locked, Some(true));
        assert_eq!(request.evidence, Some(true));
    }
}
