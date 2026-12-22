//! Postal addresses on file, for billing.

use crate::{CountryCode, Uuid};
use serde::{Deserialize, Serialize};

/// A postal address on file, for billing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Address {
    /// The id of the address.
    pub id: Uuid,
    /// The first line.
    pub address_line_1: String,
    /// The second line, absent when there is none.
    pub address_line_2: Option<String>,
    /// The city.
    pub city: String,
    /// The postcode, absent where there is none.
    pub postcode: Option<String>,
    /// The country, as an ISO 3166-1 alpha-2 code.
    pub country: CountryCode,
}
