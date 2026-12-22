//! Paging of listings, and helpers to read and write languages.

use codes_iso_639::part_1::LanguageCode;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::str::FromStr;

/// A page of a listing. Each method says its order, its default page size and its largest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ListRequest {
    /// How many entries to skip, none when absent.
    pub offset: Option<u32>,
    /// How many entries to give at most, the method's default when absent.
    pub limit: Option<u32>,
}

/// Writes a language as its ISO 639-1 code, for `#[serde(serialize_with)]`.
pub fn serialize_lang<S>(v: &LanguageCode, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(v.code())
}

/// Reads a language from its ISO 639-1 code, for `#[serde(deserialize_with)]`.
pub fn deserialize_lang<'de, D>(deserializer: D) -> Result<LanguageCode, D::Error>
where
    D: Deserializer<'de>,
{
    let buf = String::deserialize(deserializer)?;

    LanguageCode::from_str(&buf).map_err(serde::de::Error::custom)
}

/// The name serde writes for a variant without contents, for text that carries it alone (CSV
/// cells, database columns).
pub fn wire_name<T: serde::Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => name,
        _ => panic!("only a variant without contents has a name"),
    }
}

/// The variant serde names `name`. None for any other name, even where reading it would give
/// the enum's `Unknown`.
pub fn from_wire_name<T: serde::de::DeserializeOwned + serde::Serialize>(name: &str) -> Option<T> {
    let value = serde_json::from_value(serde_json::Value::from(name)).ok()?;
    (wire_name(&value) == name).then_some(value)
}
