use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// OpenVEX's statuses: `not_affected` and `fixed` suppress a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum VexStatus {
    NotAffected,
    Affected,
    Fixed,
    UnderInvestigation,
}

impl VexStatus {
    /// As the API serializes it.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NotAffected => "not_affected",
            Self::Affected => "affected",
            Self::Fixed => "fixed",
            Self::UnderInvestigation => "under_investigation",
        }
    }
}

impl std::fmt::Display for VexStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// OpenVEX's justifications, for `not_affected`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum VexJustification {
    ComponentNotPresent,
    VulnerableCodeNotPresent,
    VulnerableCodeNotInExecutePath,
    VulnerableCodeCannotBeControlledByAdversary,
    InlineMitigationsAlreadyExist,
}

/// A statement (`POST /organizations/{id}/vex` for Admins).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewVexStatementRequest {
    /// `CVE-2024-3094`, `GHSA-...`, `MAL-...`: 1 to 256 characters.
    pub vulnerability_id: String,
    /// The package it is about, as a purl: with a version for that version only, without for
    /// every version (`pkg:pypi/django`). Qualifiers are ignored.
    pub product: String,
    pub status: VexStatus,
    /// Required with `not_affected`, unless `impact_statement` says why; only with it.
    #[serde(default)]
    pub justification: Option<VexJustification>,
    /// Why, in words: at most 2,000 characters. Required with `not_affected` without a
    /// justification.
    #[serde(default)]
    pub impact_statement: Option<String>,
    /// After it, the statement stops applying.
    #[serde(default)]
    pub expires_date: Option<DateTime>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VexStatement {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub vulnerability_id: String,
    pub product: String,
    pub status: VexStatus,
    pub justification: Option<VexJustification>,
    pub impact_statement: Option<String>,
    pub author_user_id: Option<Uuid>,
    pub created_date: DateTime,
    pub expires_date: Option<DateTime>,
    pub revoked_date: Option<DateTime>,
    pub revoked_by_user_id: Option<Uuid>,
    /// Neither revoked nor expired: applied to matches.
    pub live: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VexStatementList {
    /// Newest first, revoked and expired ones included.
    pub statements: Vec<VexStatement>,
}
