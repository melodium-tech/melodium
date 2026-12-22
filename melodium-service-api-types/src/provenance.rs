//! The keys provenance statements of runs are signed with.

use crate::DateTime;
use serde::{Deserialize, Serialize};

/// How a key signs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ProvenanceAlgorithm {
    /// Ed25519 signatures.
    Ed25519,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// A key provenance statements are signed with, current or retired: retired keys stay published
/// so older statements still verify.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProvenanceKey {
    /// As DSSE signatures name it (`keyid`).
    pub key_id: String,
    /// How it signs.
    pub algorithm: ProvenanceAlgorithm,
    /// The raw 32-byte public key, base64.
    pub public_key: String,
    /// The same as PEM (SubjectPublicKeyInfo), for cosign and openssl.
    pub public_key_pem: String,
    /// When it was made.
    pub created_date: DateTime,
    /// Since when it signs nothing new, none for the current key.
    pub retired_date: Option<DateTime>,
}

/// The keys provenance statements are signed with, as `provenance_keys` gives them.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProvenanceKeyList {
    /// Oldest first.
    pub keys: Vec<ProvenanceKey>,
}
