use crate::{
    deserialize_lang, serialize_lang, CountryCode, LanguageCode, OrganizationType, TimeZone, Uuid,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationRegistration {
    pub display_name: String,
    pub name: String,
    pub shared_email: String,
    pub r#type: OrganizationType,
    pub country: CountryCode,
    pub vat_number: String,
    pub address: Option<AddressRegistration>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct UserRegistration {
    pub name: String,
    pub email: String,
    pub other_email_1: Option<String>,
    pub other_email_2: Option<String>,
    pub other_email_3: Option<String>,
    #[serde(
        serialize_with = "serialize_lang",
        deserialize_with = "deserialize_lang"
    )]
    pub language: LanguageCode,
    pub country: CountryCode,
    pub timezone: TimeZone,
    pub address: Option<AddressRegistration>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AddressRegistration {
    pub address_line_1: String,
    pub address_line_2: Option<String>,
    pub city: String,
    pub postcode: Option<String>,
    pub country: CountryCode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct GenericRegistration {
    pub email: String,
    pub token: String,
    pub organization: OrganizationRegistration,
    pub user: UserRegistration,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewUserRegistration {
    pub organization: Uuid,
    pub user: UserRegistration,
}
