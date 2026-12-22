//! Registering users and organizations.

use crate::{
    deserialize_lang, serialize_lang, CountryCode, LanguageCode, OrganizationType, TimeZone, Uuid,
};
use serde::{Deserialize, Serialize};

/// The billing profile of an organization, to create it at registration or to replace it
/// (`organization_update`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationRegistration {
    /// The name shown for it.
    pub display_name: String,
    /// Its legal name.
    pub name: String,
    /// The address the API writes to about the organization.
    pub shared_email: String,
    /// What kind of organization it is.
    pub r#type: OrganizationType,
    /// Its billing country, as an ISO 3166-1 alpha-2 code.
    pub country: CountryCode,
    /// Its VAT number, empty when it has none; checked against the EU register.
    pub vat_number: String,
    /// Its billing address; absent leaves the address on file as it is.
    pub address: Option<AddressRegistration>,
}

/// A new user, at registration or as an Admin creates them (`register_user`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct UserRegistration {
    /// Their name.
    pub name: String,
    /// The email address they sign in with.
    pub email: String,
    /// Another address of theirs, if any.
    pub other_email_1: Option<String>,
    /// Another address of theirs, if any.
    pub other_email_2: Option<String>,
    /// Another address of theirs, if any.
    pub other_email_3: Option<String>,
    /// Their language, as an ISO 639-1 code.
    #[serde(
        serialize_with = "serialize_lang",
        deserialize_with = "deserialize_lang"
    )]
    pub language: LanguageCode,
    /// Their country, as an ISO 3166-1 alpha-2 code.
    pub country: CountryCode,
    /// Their time zone, as an IANA name such as `Europe/Paris`.
    pub timezone: TimeZone,
    /// Their postal address, if they give one.
    pub address: Option<AddressRegistration>,
}

/// A postal address to record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AddressRegistration {
    /// The first line.
    pub address_line_1: String,
    /// The second line, if any.
    pub address_line_2: Option<String>,
    /// The city.
    pub city: String,
    /// The postcode, if the country has them.
    pub postcode: Option<String>,
    /// The country, as an ISO 3166-1 alpha-2 code.
    pub country: CountryCode,
}

/// A registration, for `register`: the code that proves the address, the user and their
/// organization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct GenericRegistration {
    /// The address the code was sent to; `user.email` must be the same.
    pub email: String,
    /// The code sent by `auth_login` or an invitation, or the token of a social sign-in with an
    /// unknown account.
    pub token: String,
    /// The organization to create, with the user as its Admin. Ignored for an invitation, whose
    /// organization the user joins.
    pub organization: OrganizationRegistration,
    /// The user to create.
    pub user: UserRegistration,
}

/// A user an Admin creates in their organization, for `register_user`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewUserRegistration {
    /// The organization the user joins as a Lambda member.
    pub organization: Uuid,
    /// The user to create.
    pub user: UserRegistration,
}
