//! Reports of leaked tokens, and checking and revoking tokens.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// What kind of token was disclosed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum TokenDisclosureKind {
    /// A session of a user (`cad_u_`).
    User,
    /// A run token (`cad_r_`).
    Run,
    /// A cluster token (`cad_c_`).
    Cluster,
    /// The token of the machine executing a run (`cad_v_`).
    Machine,
    /// The token of the applications of a Clever Cloud add-on (`cad_cc_`).
    CleverCloud,
    /// The token a provider machine exchanges for its machine token (`cad_b_`).
    Bootstrap,
    /// An artifact token (`cad_a_`).
    Artifact,
    /// The token of a cache scope (`cad_cs_`).
    CacheScope,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// Who reported a token as leaked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum TokenDisclosureReporter {
    /// GitHub secret scanning.
    Github,
    /// GitLab's token revocation.
    Gitlab,
    /// Someone, through `POST /token/revoke`.
    Public,
}

/// What reporting the token did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum TokenDisclosureOutcome {
    /// It was live, and is revoked.
    Revoked,
    /// It was revoked already.
    AlreadyRevoked,
    /// No token of the API has this value.
    Unknown,
}

/// A report that a token of an organization leaked, and what came of it (`token_disclosures`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct TokenDisclosure {
    /// The id of the report.
    pub id: Uuid,
    /// What kind of token it is.
    pub token_kind: TokenDisclosureKind,
    /// Its prefix and last 4 characters, e.g. `cad_r_...k3Pz`.
    pub token_hint: String,
    /// The user the token acted for, absent for tokens of no user.
    pub user_id: Option<Uuid>,
    /// Who reported it.
    pub reporter: TokenDisclosureReporter,
    /// Where the reporter found it, as it says (`commit`, `npm`...).
    pub source: Option<String>,
    /// A public URL where it was found.
    pub url: Option<String>,
    /// When the report came.
    pub received_date: DateTime,
    /// What the report did.
    pub outcome: TokenDisclosureOutcome,
}

/// Leak reports of an organization, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct TokenDisclosureList {
    /// The reports.
    pub list: Vec<TokenDisclosure>,
}

/// The answer to `GET /token/check` for a live token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct TokenCheck {
    /// What kind of token it is.
    pub kind: TokenDisclosureKind,
}

/// `POST /token/revoke`: at most 100 tokens at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct TokenRevocationRequest {
    /// The token values, at most 100.
    pub tokens: Vec<String>,
}
