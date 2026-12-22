//! Organizations, their billing profile and what their members may see.

use crate::{Address, CountryCode, DateTime, OrganizationType, Uuid};
use serde::{Deserialize, Serialize};

/// Organizations, as `organization_list` gives them to core staff.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationList {
    /// The organizations.
    pub list: Vec<Organization>,
}

/// An invitation to join an organization, for `organization_invite`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationInviteArgs {
    /// The id of the organization, as text. It goes in the address of the call.
    pub organization: String,
    /// The email address invited.
    pub email: String,
}

/// Display name change, independent from the billing details (legal name, VAT, address).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationDisplayName {
    /// The new display name, not empty once trimmed.
    pub display_name: String,
}

/// An organization, as its members see it: the account runs, plans and storage belong to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Organization {
    /// The id of the organization.
    pub id: Uuid,
    /// The name shown for it, in the console and on public pages.
    pub display_name: String,
    /// Its legal name, for billing.
    pub name: String,
    /// What kind of organization it is.
    pub r#type: OrganizationType,
    /// Its country, as an ISO 3166-1 alpha-2 code.
    pub country: CountryCode,
    /// Whether members need a second factor to act on the organization.
    #[serde(default)]
    pub require_mfa: bool,
}

/// An organization with its billing profile, for its Admins and core staff (`organization_billing`,
/// `organization_update`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct DetailedOrganization {
    /// The id of the organization.
    pub id: Uuid,
    /// The name shown for it.
    pub display_name: String,
    /// Its legal name, for billing.
    pub name: String,
    /// What kind of organization it is.
    pub r#type: OrganizationType,
    /// When it was registered.
    pub registration_date: DateTime,
    /// When it was removed, absent while it exists.
    pub removal_date: Option<DateTime>,
    /// The address the API writes to about the organization, such as the end of a trial.
    pub shared_email: String,
    /// Its billing country, as an ISO 3166-1 alpha-2 code.
    pub country: CountryCode,
    /// Its VAT number, empty when it has none.
    pub vat_number: String,
    /// Whether the EU register confirmed the VAT number when the profile was last saved.
    pub vat_number_verified: bool,
    /// The billing address on file, if any.
    pub address: Option<Address>,
    /// Whether members need a second factor to act on the organization.
    #[serde(default)]
    pub require_mfa: bool,
}

/// What the caller may see in an organization, from their role, as `organization_authorizations`
/// tells it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationAuthorizations {
    /// Whether they may list the members.
    pub user_list: bool,
    /// Whether they may list the cluster tokens.
    pub cluster_token_list: bool,
    /// Whether they may create cluster tokens for shared or dedicated clusters, and not only
    /// self-managed ones.
    pub cluster_token_service_mode_choice: bool,
    /// Whether they may read the details of its clusters.
    pub cluster_details: bool,
    /// Whether they may list every organization, as core staff.
    pub browse_organizations: bool,
}
