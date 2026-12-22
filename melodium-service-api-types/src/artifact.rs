//! Listing, changing and following the artifacts of runs.

use crate::{Artifact, ArtifactAccess, ArtifactRetention, DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// Artifacts of a run or a group, each with its files.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactList {
    /// The artifacts.
    pub artifacts: Vec<Artifact>,
}

/// What to change in an artifact, for `artifact_update`. What is absent stays as it is.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactUpdateRequest {
    /// Who may read it from now on.
    #[serde(default)]
    pub access: Option<ArtifactAccess>,
    /// `days` count from now. A locked artifact's expiry is only pushed back.
    #[serde(default)]
    pub retention: Option<ArtifactRetention>,
}

/// What changed in an artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactEventKind {
    /// It was pushed by its run.
    Pushed,
    /// Who may read it changed.
    Access,
    /// How long it is kept changed.
    Retention,
    /// It was locked.
    Locked,
    /// It was deleted.
    Deleted,
    /// It expired.
    Expired,
}

/// A change of an artifact (`artifact_events`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactEvent {
    /// What changed.
    pub kind: ArtifactEventKind,
    /// The value before, absent when the change has none.
    pub old_value: Option<String>,
    /// The value after, absent when the change has none.
    pub new_value: Option<String>,
    /// The member who made the change, if one did.
    pub user_id: Option<Uuid>,
    /// The run that made it, if one did. Neither for expiry.
    pub run_id: Option<Uuid>,
    /// When it happened.
    pub event_date: DateTime,
}

/// The changes of an artifact (`artifact_events`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactEventList {
    /// Oldest first.
    pub events: Vec<ArtifactEvent>,
}
