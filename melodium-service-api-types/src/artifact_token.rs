//! Read-only tokens for systems outside the API to read the artifacts of an organization.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// A read-only token for systems outside the API to read the artifacts of an organization, without
/// its value.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactToken {
    /// The id of the token.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Names the token without giving it away: `cad_a_...k3Pz`.
    pub hint: String,
    /// Limits it to the artifacts of this run.
    pub run_id: Option<Uuid>,
    /// Limits it to the artifacts whose name starts with this.
    pub name_prefix: Option<String>,
    /// The Admin who created it, absent once their account is removed.
    pub created_by_user_id: Option<Uuid>,
    /// When it was created.
    pub created_date: DateTime,
    /// When it stops working, absent when only revoking stops it.
    pub expire_date: Option<DateTime>,
    /// When it was revoked, absent while it is not.
    pub revoked_date: Option<DateTime>,
    /// When it was last used, absent until then.
    pub last_used_date: Option<DateTime>,
}

/// The artifact tokens of an organization (`artifact_tokens`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ArtifactTokenList {
    /// Newest first, revoked and expired ones included.
    pub tokens: Vec<ArtifactToken>,
}

/// An artifact token to create, for `artifact_token_create`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewArtifactTokenRequest {
    /// Its name.
    pub name: String,
    /// Limits it to the artifacts of this run.
    #[serde(default)]
    pub run_id: Option<Uuid>,
    /// Limits it to the artifacts whose name starts with this.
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
    /// The token, as listings give it.
    pub token: ArtifactToken,
    /// Its value, given this once.
    pub value: String,
}

impl std::fmt::Debug for NewArtifactTokenResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NewArtifactTokenResponse")
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}
