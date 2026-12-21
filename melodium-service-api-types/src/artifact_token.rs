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
