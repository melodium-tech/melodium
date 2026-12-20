use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactToken {
    pub id: Uuid,
    pub name: String,
    /// Names the token without giving it away: `cad_a_...k3Pz`.
    pub hint: String,
    /// Limits it to the artifacts of this run.
    pub run_id: Option<Uuid>,
    /// Limits it to the artifacts whose name starts with this.
    pub name_prefix: Option<String>,
    pub created_by_user_id: Option<Uuid>,
    pub created_date: DateTime,
    pub expire_date: Option<DateTime>,
    pub revoked_date: Option<DateTime>,
    pub last_used_date: Option<DateTime>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactTokenList {
    /// Newest first, revoked and expired ones included.
    pub tokens: Vec<ArtifactToken>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewArtifactTokenRequest {
    pub name: String,
    #[serde(default)]
    pub run_id: Option<Uuid>,
    #[serde(default)]
    pub name_prefix: Option<String>,
    /// None: until revoked.
    #[serde(default)]
    pub expire_date: Option<DateTime>,
}

/// The new token and, this once, its value.
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewArtifactTokenResponse {
    pub token: ArtifactToken,
    pub value: String,
}

impl std::fmt::Debug for NewArtifactTokenResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NewArtifactTokenResponse")
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}
