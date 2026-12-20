use crate::{CurrencyCode, DateTime, Uuid};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// What a Clever Cloud charge was taken for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum CleverCloudChargeKind {
    /// The month ended with the add-on running: counted on the last day of the month.
    Monthly,
    /// The add-on was deleted: counted then, billed up to the deletion day (excluded).
    Final,
}

/// Where a Clever Cloud charge stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum CleverCloudChargeStatus {
    /// Waiting to be sent to Clever Cloud.
    Pending,
    /// Nothing to bill (no user, or no billed day), never sent.
    Skipped,
    /// On the customer's Clever Cloud invoice: the one of the 1st after it was sent.
    Sent,
    /// Refused by Clever Cloud, or given up on: core staff settle it.
    Failed,
    /// Sent without a clear answer, being checked against what Clever Cloud recorded.
    Unknown,
}

/// What a Clever Cloud add-on was charged for a month. Amounts are in cents of `currency`,
/// excluding VAT: Clever Cloud adds VAT on its invoice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CleverCloudCharge {
    pub id: Uuid,
    /// First day of the billed month (`YYYY-MM-DD`, UTC).
    #[cfg_attr(feature = "typescript", tsify(type = "string"))]
    pub period_start: NaiveDate,
    /// First billed day.
    #[cfg_attr(feature = "typescript", tsify(type = "string"))]
    pub billed_from: NaiveDate,
    /// Day after the last billed one (excluded).
    #[cfg_attr(feature = "typescript", tsify(type = "string"))]
    pub billed_to: NaiveDate,
    pub kind: CleverCloudChargeKind,
    /// Plan id at the time of the count, applying to the whole month.
    pub plan: String,
    /// Users counted: every member except the add-on's technical account.
    pub seats: u32,
    /// Per user and full month.
    pub unit_price_cents: u32,
    pub amount_cents: u64,
    pub currency: CurrencyCode,
    pub status: CleverCloudChargeStatus,
    /// When the users were counted.
    pub snapshot_date: DateTime,
    pub sent_date: Option<DateTime>,
}

/// What the current month would be charged if the users were counted now. Never stored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CleverCloudChargeEstimate {
    #[cfg_attr(feature = "typescript", tsify(type = "string"))]
    pub period_start: NaiveDate,
    #[cfg_attr(feature = "typescript", tsify(type = "string"))]
    pub billed_from: NaiveDate,
    /// Day after the last billed one (excluded): the first day of the next month.
    #[cfg_attr(feature = "typescript", tsify(type = "string"))]
    pub billed_to: NaiveDate,
    pub plan: String,
    pub seats: u32,
    pub unit_price_cents: u32,
    pub amount_cents: u64,
    pub currency: CurrencyCode,
    /// When the users of this month will be counted: the last day of the month, 22:00 UTC.
    pub snapshot_date: DateTime,
}

/// An organization's Clever Cloud charges, newest first, and the estimate of the current month
/// while its add-on runs and the month is not charged yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct CleverCloudCharges {
    pub list: Vec<CleverCloudCharge>,
    pub current_month: Option<CleverCloudChargeEstimate>,
}
