//! Users and their profiles.

use crate::{
    deserialize_lang, serialize_lang, CountryCode, DateTime, LanguageCode, TimeZone, UserState,
    Uuid,
};
use serde::{Deserialize, Serialize};

/// A user, as others see them: in member lists and to core staff.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct User {
    /// The id of the user.
    pub id: Uuid,
    /// Their name.
    pub name: String,
    /// The email address they sign in with.
    pub email: String,
    /// Their language, as an ISO 639-1 code.
    #[serde(
        serialize_with = "serialize_lang",
        deserialize_with = "deserialize_lang"
    )]
    pub language: LanguageCode,
    /// Their country, as an ISO 3166-1 alpha-2 code.
    pub country: CountryCode,
}

/// The account of the signed-in user, with its details (`user_me`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct DetailedUser {
    /// The id of the user.
    pub id: Uuid,
    /// Their name.
    pub name: String,
    /// The email address they sign in with.
    pub email: String,
    /// Another address of theirs, absent when they gave none.
    pub other_email_1: Option<String>,
    /// Another address of theirs, absent when they gave none.
    pub other_email_2: Option<String>,
    /// Another address of theirs, absent when they gave none.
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
    /// The id of their postal address, absent when they gave none.
    pub address_id: Option<Uuid>,
    /// Where the account stands.
    pub state: UserState,
    /// When they registered.
    pub registration_date: DateTime,
    /// When the account was removed, absent while it exists.
    pub removal_date: Option<DateTime>,
}

/// A new password, for `user_set_password`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SetPassword {
    /// The password, as typed.
    pub password: String,
}

/// What a user tells about themselves, as `user_profile` gives it and `user_profile_update` changes
/// it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct UserProfile {
    /// Their name.
    pub name: String,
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
}
