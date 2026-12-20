use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// What kind of token was disclosed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum TokenDisclosureKind {
    User,
    Run,
    Cluster,
    Machine,
    CleverCloud,
    Bootstrap,
    Artifact,
    CacheScope,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum TokenDisclosureOutcome {
    Revoked,
    AlreadyRevoked,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct TokenDisclosure {
    pub id: Uuid,
    pub token_kind: TokenDisclosureKind,
    /// Its prefix and last 4 characters, e.g. `cad_r_...k3Pz`.
    pub token_hint: String,
    pub user_id: Option<Uuid>,
    pub reporter: TokenDisclosureReporter,
    /// Where the reporter found it, as it says (`commit`, `npm`...).
    pub source: Option<String>,
    /// A public URL where it was found.
    pub url: Option<String>,
    pub received_date: DateTime,
    pub outcome: TokenDisclosureOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct TokenDisclosureList {
    pub list: Vec<TokenDisclosure>,
}

/// The answer to `GET /token/check` for a live token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct TokenCheck {
    pub kind: TokenDisclosureKind,
}

/// `POST /token/revoke`: at most 100 tokens at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct TokenRevocationRequest {
    pub tokens: Vec<String>,
}
