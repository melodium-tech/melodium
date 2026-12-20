use crate::{
    deserialize_lang, serialize_lang, CountryCode, DateTime, LanguageCode, TimeZone, UserState,
    Uuid,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    #[serde(
        serialize_with = "serialize_lang",
        deserialize_with = "deserialize_lang"
    )]
    pub language: LanguageCode,
    pub country: CountryCode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct DetailedUser {
    pub id: Uuid,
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
    pub address_id: Option<Uuid>,
    pub state: UserState,
    pub registration_date: DateTime,
    pub removal_date: Option<DateTime>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SetPassword {
    pub password: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct UserProfile {
    pub name: String,
    #[serde(
        serialize_with = "serialize_lang",
        deserialize_with = "deserialize_lang"
    )]
    pub language: LanguageCode,
    pub country: CountryCode,
    pub timezone: TimeZone,
}
