//! Buying a plan.

use crate::{BillingPeriod, CurrencyCode, Uuid};
use serde::{Deserialize, Serialize};

/// How a plan is paid for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    /// By card, on a payment page the payer is sent to.
    Card,
    /// By SEPA direct debit, once the payer signs the mandate. Not for individuals.
    Sepa,
}

/// A plan an organization can buy, in one currency, with its prices (`plan_suggestion`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanPaymentSuggestion {
    /// The organization it is for.
    pub organization: Uuid,
    /// The name of the plan, to give back to `plan_subscribe`.
    pub plan: String,
    /// The currency of the prices, as an ISO 4217 code.
    pub currency: CurrencyCode,
    /// The least number of users a subscription may pay for: the members the organization has now.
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

/// The purchase of a plan for an organization, for `plan_subscribe`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanPaymentRequest {
    /// The organization that buys it.
    pub organization: Uuid,
    /// The name of the plan, as `plan_suggestion` gives it.
    pub plan: String,
    /// The currency to pay in, one `plan_suggestion` gives for the organization.
    pub currency: CurrencyCode,
    /// The number of users paid for, at least the number of members.
    pub users: u32,
    /// How often it is paid for.
    pub billing_period: BillingPeriod,
    /// How it is paid for.
    pub payment_method: PaymentMethod,
    /// Path (starting with `/`) on the frontend to send the browser back to after a card
    /// payment, e.g. `/en/dashboard/organization`. The API appends `?payment=success`,
    /// `?payment=failed` or `?payment=error`. Ignored for SEPA, which has no return redirect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub return_path: Option<String>,
}

/// A purchase started by `plan_subscribe`: the plan is active once the payment made at
/// `payment_link` is confirmed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PlanPaymentResponse {
    /// The organization that buys it.
    pub organization: Uuid,
    /// The name of the plan.
    pub plan: String,
    /// The id of the purchase.
    pub payment_id: Uuid,
    /// Where the payer pays by card, or signs the SEPA mandate.
    pub payment_link: String,
}
