//! Redeeming a coupon.

use serde::{Deserialize, Serialize};

/// Redeems a coupon for an organization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CouponRedemptionRequest {
    /// The code, in any case. Surrounding spaces are ignored.
    pub code: String,
}
