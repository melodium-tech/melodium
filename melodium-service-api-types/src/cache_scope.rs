use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheScope {
    pub id: Uuid,
    /// Unique among the organization's scopes.
    pub name: String,
    pub description: Option<String>,
    /// Names the token without giving it away: `cad_cs_...k3Pz`.
    pub hint: String,
    /// Runs without a scope restore from this one what they miss in their own caches, and never
    /// write here. Hands its caches to the code those runs execute.
    pub readable_without_scope: bool,
    pub created_by_user_id: Option<Uuid>,
    pub added_date: DateTime,
    pub rotated_date: Option<DateTime>,
    /// The token was reported as leaked: runs are refused until it is rotated.
    pub revoked_date: Option<DateTime>,
    /// Caches of the scope not being deleted, and their bytes.
    pub caches: u64,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheScopeList {
    /// By name.
    pub scopes: Vec<CacheScope>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewCacheScopeRequest {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub readable_without_scope: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheScopeUpdateRequest {
    pub description: Option<String>,
    pub readable_without_scope: bool,
}

/// The scope and, this once, its token.
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewCacheScopeResponse {
    pub scope: CacheScope,
    pub value: String,
}

impl std::fmt::Debug for NewCacheScopeResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NewCacheScopeResponse")
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}
