//! Roles of users in organizations.

use crate::{DateTime, Organization, User};
use serde::{Deserialize, Serialize};

/// The role of a user in an organization. Roles of the core organization make its members core
/// staff, who read what members read in any organization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    /// Admin of the core organization: core staff, with the platform's administration.
    CoreAdmin,
    /// Operator of the core organization: core staff.
    CoreOperator,
    /// Manages the organization: its members, billing, secrets rules, storage and policies.
    Admin,
    /// Runs and operates: secrets, provider credentials, caches and artifacts, but not members or
    /// billing.
    Operator,
    /// A member who starts and reads runs, and reads what members read.
    Lambda,
    /// A role this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// A membership: a user with their role in an organization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct UserRoleOrganization {
    /// The role.
    pub role: UserRole,
    /// The organization, given in the organizations of a user and absent in the members of an
    /// organization.
    pub organization: Option<Organization>,
    /// The user, given in the members of an organization and absent in the organizations of a user.
    pub user: Option<User>,
    /// When the membership began.
    pub setup_date: DateTime,
    /// Whether the member has a second factor turned on. Only in the member list of an
    /// organization, which its Admins and core staff read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", tsify(optional))]
    pub second_factor: Option<bool>,
}

/// Memberships, of a user or of an organization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct UserRoleOrganizationList {
    /// The memberships.
    pub list: Vec<UserRoleOrganization>,
}

/// A role an organization Admin gives a member. Core staff roles are not given this way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
    /// Admin of the organization.
    Admin,
    /// Operator of the organization.
    Operator,
    /// Lambda member of the organization.
    Lambda,
}

/// The role to give a member, for `organization_member_role`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct MemberRoleChange {
    /// The new role.
    pub role: MemberRole,
}
