//! The plans of organizations.

use crate::{BillingPeriod, DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// A plan of an organization: what it bought, was granted, or redeemed (`organization_plans`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Plan {
    /// The id of the plan.
    pub id: Uuid,
    /// The id of the organization.
    pub organization: Uuid,
    /// Which plan it is, by name: `basic`, `pro`, `trial`, `open_source`, or another the API
    /// grants.
    pub plan: String,
    /// When it started.
    pub start_date: DateTime,
    /// When it was last renewed, its start date until then.
    pub last_renewal: DateTime,
    /// When it ends, absent when it has no end.
    pub end_date: Option<DateTime>,
    /// Whether it was activated: a bought plan is not until its payment is confirmed. An active
    /// plan applies until its end date, and through a grace period after for some.
    pub active: bool,
    /// How often it is paid for.
    pub billing_period: BillingPeriod,
}

/// The plans of an organization, the latest renewed first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanList {
    /// The plans.
    pub list: Vec<Plan>,
}
