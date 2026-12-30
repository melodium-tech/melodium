//! The kinds of organizations.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// Where the proof that an organization owns a domain stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum DomainStatus {
    /// Declared, its record not found yet.
    Pending,
    /// Its record was found.
    Verified,
    /// Its record was missing for 7 days: it no longer counts until verified again.
    Suspended,
    /// A status this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// A domain an organization declared as its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationDomain {
    /// Its id.
    pub id: Uuid,
    /// The domain, lowercase, in its ASCII form.
    pub domain: String,
    /// Where its proof stands.
    pub status: DomainStatus,
    /// The name of the `TXT` record to publish.
    pub record_name: String,
    /// The value of the record to publish.
    pub record_value: String,
    /// When it was declared, ISO 8601.
    pub added_date: DateTime,
    /// When it was verified, ISO 8601; absent until then.
    pub verified_date: Option<DateTime>,
    /// When its record was last looked for, ISO 8601.
    pub last_check_date: Option<DateTime>,
    /// Since when the record has been missing, ISO 8601; absent while it is found. A verified domain
    /// is suspended 7 days after that.
    pub failing_since: Option<DateTime>,
}

/// The domains of an organization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationDomainList {
    /// The domains, oldest first.
    pub list: Vec<OrganizationDomain>,
}

/// A domain to declare.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationDomainRequest {
    /// The domain, such as `example.com`.
    pub domain: String,
}
