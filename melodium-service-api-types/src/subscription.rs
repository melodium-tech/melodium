//! Subscriptions to plans.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// A user's subscription to a plan of an organization (`organization_subscriptions`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Subscription {
    /// The id of the subscription.
    pub id: Uuid,
    /// The id of the plan.
    pub plan: Uuid,
    /// The id of the user subscribed.
    pub user: Uuid,
    /// Its level, as a name such as `beta`.
    pub level: String,
    /// When it was added.
    pub addition_date: DateTime,
}

/// The subscriptions of an organization, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SubscriptionList {
    /// The subscriptions.
    pub list: Vec<Subscription>,
}
