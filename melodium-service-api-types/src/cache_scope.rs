//! Cache scopes, which keep apart the caches of the runs holding their token.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// A cache scope of an organization: caches kept apart for the runs that hold its token.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheScope {
    /// The id of the scope.
    pub id: Uuid,
    /// Unique among the organization's scopes.
    pub name: String,
    /// Its description, absent when it has none.
    pub description: Option<String>,
    /// Names the token without giving it away: `cad_cs_...k3Pz`.
    pub hint: String,
    /// Runs without a scope restore from this one what they miss in their own caches, and never
    /// write here. Hands its caches to the code those runs execute.
    pub readable_without_scope: bool,
    /// The member who created it, absent once their account is removed.
    pub created_by_user_id: Option<Uuid>,
    /// When it was created.
    pub added_date: DateTime,
    /// When its token was last replaced, absent until then.
    pub rotated_date: Option<DateTime>,
    /// The token was reported as leaked: runs are refused until it is rotated.
    pub revoked_date: Option<DateTime>,
    /// Caches of the scope not being deleted, and their bytes.
    pub caches: u64,
    /// Bytes of its caches.
    pub size: u64,
}

/// The cache scopes of an organization (`cache_scopes`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheScopeList {
    /// By name.
    pub scopes: Vec<CacheScope>,
}

/// A cache scope to create, for `cache_scope_create`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewCacheScopeRequest {
    /// Its name, unique among the organization's scopes.
    pub name: String,
    /// Its description, if any.
    #[serde(default)]
    pub description: Option<String>,
    /// Whether runs without a scope restore from it what they miss.
    #[serde(default)]
    pub readable_without_scope: bool,
}

/// What to change in a cache scope, for `cache_scope_update`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CacheScopeUpdateRequest {
    /// Its description; absent removes it.
    pub description: Option<String>,
    /// Whether runs without a scope restore from it what they miss.
    pub readable_without_scope: bool,
}

/// The scope and, this once, its token.
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewCacheScopeResponse {
    /// The scope, as listings give it.
    pub scope: CacheScope,
    /// Its token, given this once.
    pub value: String,
}

impl std::fmt::Debug for NewCacheScopeResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NewCacheScopeResponse")
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}
