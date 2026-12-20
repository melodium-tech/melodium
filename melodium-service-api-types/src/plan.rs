use crate::{BillingPeriod, DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Plan {
    pub id: Uuid,
    pub organization: Uuid,
    pub plan: String,
    pub start_date: DateTime,
    pub last_renewal: DateTime,
    pub end_date: Option<DateTime>,
    pub active: bool,
    pub billing_period: BillingPeriod,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanList {
    pub list: Vec<Plan>,
}
