use crate::{Address, CountryCode, DateTime, OrganizationType, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationList {
    pub list: Vec<Organization>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationInviteArgs {
    pub organization: String,
    pub email: String,
}

/// Display name change, independent from the billing details (legal name, VAT, address).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationDisplayName {
    pub display_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Organization {
    pub id: Uuid,
    pub display_name: String,
    pub name: String,
    pub r#type: OrganizationType,
    pub country: CountryCode,
    /// Whether members need a second factor to act on the organization.
    #[serde(default)]
    pub require_mfa: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct DetailedOrganization {
    pub id: Uuid,
    pub display_name: String,
    pub name: String,
    pub r#type: OrganizationType,
    pub registration_date: DateTime,
    pub removal_date: Option<DateTime>,
    pub shared_email: String,
    pub country: CountryCode,
    pub vat_number: String,
    pub vat_number_verified: bool,
    /// The billing address on file, if any.
    pub address: Option<Address>,
    /// Whether members need a second factor to act on the organization.
    #[serde(default)]
    pub require_mfa: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationAuthorizations {
    pub user_list: bool,
    pub cluster_token_list: bool,
    pub cluster_token_service_mode_choice: bool,
    pub cluster_details: bool,
    pub browse_organizations: bool,
}
