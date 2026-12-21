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
