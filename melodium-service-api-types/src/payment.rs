use crate::{BillingPeriod, CurrencyCode, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Card,
    Sepa,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanPaymentSuggestion {
    pub organization: Uuid,
    pub plan: String,
    pub currency: CurrencyCode,
    pub minimum_users: u32,
    /// In cents (e.g. `2900` = 29.00 EUR), not major units. Net of VAT - see
    /// `vat_rate_tenths_percent`.
    pub user_price: u32,
    /// Per-seat price for one month when billed monthly, in cents, net of VAT. This is the
    /// amount charged each month per seat (`user_price` plus the monthly premium), so clients
    /// never need to know the premium itself.
    pub monthly_user_price: u32,
    /// The VAT rate that would apply to a charge for this organization right now, in tenths of
    /// a percent (e.g. `200` = 20.0%), computed server-side per EU digital-services rules. Use
    /// it to display a VAT-inclusive total; it isn't something the client should compute itself,
    /// since it depends on the organization's country and VIES verification status.
    pub vat_rate_tenths_percent: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanPaymentRequest {
    pub organization: Uuid,
    pub plan: String,
    pub currency: CurrencyCode,
    pub users: u32,
    pub billing_period: BillingPeriod,
    pub payment_method: PaymentMethod,
    /// Path (starting with `/`) on the frontend to send the browser back to after a card
    /// payment, e.g. `/en/dashboard/organization`. The API appends `?payment=success`,
    /// `?payment=failed` or `?payment=error`. Ignored for SEPA, which has no return redirect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub return_path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanPaymentResponse {
    pub organization: Uuid,
    pub plan: String,
    pub payment_id: Uuid,
    pub payment_link: String,
}
