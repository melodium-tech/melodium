use crate::{Artifact, ArtifactAccess, ArtifactRetention, DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactList {
    pub artifacts: Vec<Artifact>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactUpdateRequest {
    #[serde(default)]
    pub access: Option<ArtifactAccess>,
    /// `days` count from now. A locked artifact's expiry is only pushed back.
    #[serde(default)]
    pub retention: Option<ArtifactRetention>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactEventKind {
    Pushed,
    Access,
    Retention,
    Locked,
    Deleted,
    Expired,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactEvent {
    pub kind: ArtifactEventKind,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    /// The member who made the change, if one did.
    pub user_id: Option<Uuid>,
    /// The run that made it, if one did. Neither for expiry.
    pub run_id: Option<Uuid>,
    pub event_date: DateTime,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactEventList {
    /// Oldest first.
    pub events: Vec<ArtifactEvent>,
}
