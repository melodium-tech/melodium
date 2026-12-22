//! How often a plan is paid for.

use serde::{Deserialize, Serialize};

/// How often a plan is paid for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum BillingPeriod {
    /// Every month (30 days), at a higher price per user than yearly.
    Monthly,
    /// Once a year (365 days).
    Annual,
}
