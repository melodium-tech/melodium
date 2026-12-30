//! VEX statements: an organization's exceptions to vulnerability findings.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// OpenVEX's statuses: `not_affected` and `fixed` suppress a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum VexStatus {
    /// The product is not affected: the finding is suppressed.
    NotAffected,
    /// The product is affected.
    Affected,
    /// The product is fixed: the finding is suppressed.
    Fixed,
    /// Being looked into.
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
    /// The vulnerable component is not in the product.
    ComponentNotPresent,
    /// The vulnerable code is not in the product.
    VulnerableCodeNotPresent,
    /// The vulnerable code is never executed.
    VulnerableCodeNotInExecutePath,
    /// An attacker cannot reach the vulnerable code.
    VulnerableCodeCannotBeControlledByAdversary,
    /// Mitigations in the product already prevent it.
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
    /// What the statement says of the product.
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

/// A VEX statement of an organization: an exception to vulnerability findings.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VexStatement {
    /// The id of the statement.
    pub id: Uuid,
    /// The organization.
    pub organization_id: Uuid,
    /// The vulnerability.
    pub vulnerability_id: String,
    /// The package, as a purl.
    pub product: String,
    /// What it says of the product.
    pub status: VexStatus,
    /// Its justification, absent when it gives none.
    pub justification: Option<VexJustification>,
    /// Why, in words, absent when it gives none.
    pub impact_statement: Option<String>,
    /// The Admin who stated it, absent when unknown.
    pub author_user_id: Option<Uuid>,
    /// When it was stated.
    pub created_date: DateTime,
    /// When it stops applying, absent when it does not expire.
    pub expires_date: Option<DateTime>,
    /// When it was revoked, absent while it is not.
    pub revoked_date: Option<DateTime>,
    /// The Admin who revoked it, absent while it is not revoked.
    pub revoked_by_user_id: Option<Uuid>,
    /// Neither revoked nor expired: applied to matches.
    pub live: bool,
}

/// The VEX statements of an organization (`organization_vex_statements`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VexStatementList {
    /// Newest first, revoked and expired ones included.
    pub statements: Vec<VexStatement>,
}
