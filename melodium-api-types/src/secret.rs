use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecretVersionInfo {
    pub version: u32,
    pub created_date: DateTime,
    pub created_by_user_id: Option<Uuid>,
    pub created_by_run_id: Option<Uuid>,
}
