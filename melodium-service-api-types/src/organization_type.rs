//! The kinds of organizations.

use serde::{Deserialize, Serialize};

/// What kind of organization an organization is. An `individual` needs no VAT number to buy a plan,
/// and cannot pay by SEPA direct debit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum OrganizationType {
    /// The organization of the platform's staff, whose members are core staff.
    Core,
    /// A company.
    Company,
    /// An association.
    Association,
    /// A public institution.
    Institution,
    /// A person on their own.
    Individual,
    /// A kind this version of the types does not know.
    #[serde(other)]
    Unknown,
}
