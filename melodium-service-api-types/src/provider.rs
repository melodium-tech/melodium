//! Cloud providers: their names and zones, credentials, catalogs, machines, resources and the calls
//! made to them.

use crate::{DateTime, HttpMethod, Uuid};
use serde::{Deserialize, Serialize};
use std::fmt;

/// A compute provider. Serialized as its name (`PROVIDER_NAMINGS`), read from its name or its
/// short name (#178): `aws`, the name used before, is Amazon's short name. The serde names below
/// repeat the table, for the TypeScript types; a test keeps them equal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Provider {
    /// Scaleway (`scaleway`, or `scw`).
    #[serde(alias = "scw")]
    Scaleway,
    /// Amazon Web Services (`amazon`, or `aws`).
    #[serde(rename = "amazon", alias = "aws")]
    Aws,
    /// Clever Cloud (`clever_cloud`, or `cc`).
    #[serde(alias = "cc")]
    CleverCloud,
    /// A provider this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// The names of a provider (#178). Offers are never provider names: Cellar is Clever Cloud's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderNaming {
    /// Canonical, what responses give and storage holds: the company's name, in snake case.
    pub name: &'static str,
    /// Read wherever a name is, as `name` is.
    pub short_name: &'static str,
    /// As the provider writes its name, for people.
    pub display_name: &'static str,
}

impl ProviderNaming {
    /// Whether `name` is this provider's name or short name.
    pub fn is_named(&self, name: &str) -> bool {
        name == self.name || name == self.short_name
    }

    /// The provider or reserved provider named `name` (its name or short name).
    pub fn find(name: &str) -> Option<&'static ProviderNaming> {
        PROVIDER_NAMINGS
            .iter()
            .map(|(_, naming)| naming)
            .chain(RESERVED_PROVIDER_NAMINGS)
            .find(|naming| naming.is_named(name))
    }
}

/// Every provider the API knows, with its names: the one table of provider names.
pub const PROVIDER_NAMINGS: &[(Provider, ProviderNaming)] = &[
    (
        Provider::Scaleway,
        ProviderNaming {
            name: "scaleway",
            short_name: "scw",
            display_name: "Scaleway",
        },
    ),
    (
        Provider::Aws,
        ProviderNaming {
            name: "amazon",
            short_name: "aws",
            display_name: "Amazon Web Services",
        },
    ),
    (
        Provider::CleverCloud,
        ProviderNaming {
            name: "clever_cloud",
            short_name: "cc",
            display_name: "Clever Cloud",
        },
    ),
];

/// Providers the API doesn't support yet, whose names are kept for them: a declared image
/// `gcp:<reference>` pins a provider no organization has, rather than being an image named so.
pub const RESERVED_PROVIDER_NAMINGS: &[ProviderNaming] = &[
    ProviderNaming {
        name: "google",
        short_name: "gcp",
        display_name: "Google Cloud",
    },
    ProviderNaming {
        name: "microsoft",
        short_name: "azure",
        display_name: "Microsoft Azure",
    },
    ProviderNaming {
        name: "oracle",
        short_name: "oci",
        display_name: "Oracle Cloud Infrastructure",
    },
];

impl Provider {
    /// Its names, none for `Unknown`.
    pub fn naming(&self) -> Option<&'static ProviderNaming> {
        PROVIDER_NAMINGS
            .iter()
            .find(|(provider, _)| provider == self)
            .map(|(_, naming)| naming)
    }

    /// The provider named `name` (its name or short name), none for any other.
    pub fn from_name(name: &str) -> Option<Provider> {
        PROVIDER_NAMINGS
            .iter()
            .find(|(_, naming)| naming.is_named(name))
            .map(|(provider, _)| provider.clone())
    }

    /// Canonical name: `scaleway`, `amazon`, `clever_cloud`; `unknown` for `Unknown`.
    pub fn name(&self) -> &'static str {
        self.naming().map_or("unknown", |naming| naming.name)
    }

    /// `scw`, `aws`, `cc`; `unknown` for `Unknown`.
    pub fn short_name(&self) -> &'static str {
        self.naming().map_or("unknown", |naming| naming.short_name)
    }

    /// `Scaleway`, `Amazon Web Services`, `Clever Cloud`; `Unknown provider` for `Unknown`.
    pub fn display_name(&self) -> &'static str {
        self.naming()
            .map_or("Unknown provider", |naming| naming.display_name)
    }
}

impl fmt::Display for Provider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A provider and its names, as the API serves them (`GET /provider-zones`, #178).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderNames {
    /// Its name, as everywhere in the API.
    pub provider: Provider,
    /// Accepted wherever the name is.
    pub short_name: String,
    /// For people.
    pub display_name: String,
}

impl ProviderNames {
    /// Every provider the API knows.
    pub fn all() -> Vec<ProviderNames> {
        PROVIDER_NAMINGS
            .iter()
            .map(|(provider, naming)| ProviderNames {
                provider: provider.clone(),
                short_name: naming.short_name.to_string(),
                display_name: naming.display_name.to_string(),
            })
            .collect()
    }
}

/// A machine spawned on a provider, by provider and id.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceIdentifier {
    /// The provider.
    pub provider: Provider,
    /// The id of the machine.
    pub id: Uuid,
}

/// a single zone given as `"zone": "fr-par-2"`, the shape before, is still read.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum ProviderAuthenticationCredentials {
    /// Credentials of a Scaleway project.
    #[serde(alias = "scw")]
    Scaleway {
        /// The secret key of the API key.
        api_key: String,
        /// The project the machines are created in.
        project_id: String,
        /// The zones the credentials cover, such as `fr-par-2`.
        #[serde(alias = "zone", deserialize_with = "zones_or_zone")]
        zones: Vec<String>,
    },
    /// Credentials of an Amazon Web Services account.
    #[serde(rename = "amazon", alias = "aws")]
    Aws {
        /// The access key id.
        access_key_id: String,
        /// The secret access key.
        secret_access_key: String,
        /// The account, as the API names it.
        project_id: String,
        /// The regions the credentials cover, such as `eu-west-3`.
        #[serde(alias = "zone", deserialize_with = "zones_or_zone")]
        zones: Vec<String>,
    },
    /// An API token (`api-bridge.clever-cloud.com`) of a user who may create and delete
    /// applications in `organisation_id` (`orga_...`). Clever Cloud doesn't tell an API token's
    /// expiry to the token itself: give it, so that admins are warned ahead.
    #[serde(alias = "cc")]
    CleverCloud {
        /// The API token.
        token: String,
        /// The Clever Cloud organisation the applications are created in, `orga_...`.
        organisation_id: String,
        /// The zones the credentials cover, such as `par`.
        #[serde(alias = "zone", deserialize_with = "zones_or_zone")]
        zones: Vec<String>,
        /// When the token expires; required at registration (400 without it).
        #[serde(default)]
        token_expiration: Option<DateTime>,
    },
}

/// Same as `ProviderAuthenticationCredentials`, but without secrets, for responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum ProviderAuthenticationDetails {
    /// Credentials of a Scaleway project.
    #[serde(alias = "scw")]
    Scaleway {
        /// The project the machines are created in.
        project_id: String,
        /// The zones the credentials cover.
        zones: Vec<String>,
    },
    /// Credentials of an Amazon Web Services account.
    #[serde(rename = "amazon", alias = "aws")]
    Aws {
        /// The account, as the API names it.
        project_id: String,
        /// The regions the credentials cover.
        zones: Vec<String>,
    },
    /// Credentials of a Clever Cloud organisation.
    #[serde(alias = "cc")]
    CleverCloud {
        /// The Clever Cloud organisation, `orga_...`.
        organisation_id: String,
        /// The zones the credentials cover.
        zones: Vec<String>,
        /// When the token expires, absent when it was not given.
        token_expiration: Option<DateTime>,
    },
}

/// What a provider calls the places a credential covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ProviderZoneKind {
    /// A zone of the provider (Scaleway `fr-par-2`, Clever Cloud `par`).
    Zone,
    /// A region, the provider picking the zone in it (AWS `eu-west-3`).
    Region,
}

/// A point on Earth, in decimal degrees (WGS 84).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderLocation {
    /// Latitude, in decimal degrees.
    pub latitude: f64,
    /// Longitude, in decimal degrees.
    pub longitude: f64,
}

/// A zone the API knows (#177), with what holds for it. A credential may still cover a zone
/// the API doesn't know: its check at registration decides, and such a zone has no country.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderZone {
    /// The provider.
    pub provider: Provider,
    /// As credentials give it.
    pub zone: String,
    /// Whether it is a zone or a region.
    pub kind: ProviderZoneKind,
    /// Where it is, as the provider names it.
    pub name: String,
    /// ISO 3166-1 alpha-2.
    pub country: String,
    /// Where it is, as precise as the provider says, to the city at best (Scaleway's zones are on
    /// their region's city, AWS regions named after a state or country on the city AWS's map
    /// shows): for a map, never to tell data centers apart.
    pub location: ProviderLocation,
    /// In the European Union.
    pub eu: bool,
    /// In the European Economic Area, or Switzerland (as spawn policies' `EEA`).
    pub eea: bool,
    /// Clever Cloud only: whether TCP redirections, which workers need, are verified there.
    /// A zone where they aren't is checked when a credential is registered.
    pub tcp_redirections_verified: Option<bool>,
    /// A contract the provider requires before using the zone: `hds` (French health data
    /// hosting) on Clever Cloud.
    pub contract: Option<String>,
}

/// `GET /provider-zones?provider=...`: only that provider, its zones and storage regions. Its
/// name or short name; a provider the API doesn't know is refused (400).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderZonesRequest {
    /// Only this provider, every one when absent.
    #[serde(default)]
    pub provider: Option<Provider>,
}

/// The providers, zones and storage regions the API knows (`GET /provider-zones`, #177, #178).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderZones {
    /// The providers, with their short and display names (#178).
    pub providers: Vec<ProviderNames>,
    /// Where runs spawn: zones a provider credential may cover.
    pub compute: Vec<ProviderZone>,
    /// Where storage backends may be.
    pub storage: Vec<super::StorageRegion>,
}

/// Zones as a list, or one zone as a string: `"zone": "fr-par-2"`, the shape before #174.
fn zones_or_zone<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    Ok(match OneOrMany::deserialize(deserializer)? {
        OneOrMany::One(zone) => vec![zone],
        OneOrMany::Many(zones) => zones,
    })
}

/// The zones a registered key covers from now on (#174), replacing those it had.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(deny_unknown_fields)]
pub struct ProviderAuthenticationZonesRequest {
    /// The zones, all of them; those added are checked.
    pub zones: Vec<String>,
}

/// Provider credentials to check or register, for `provider_authentication_check` and
/// `provider_authentication_add`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderAuthenticationRequest {
    /// The organization whose runs use them.
    pub organization_id: Uuid,
    /// A name to recognize them.
    pub name: String,
    /// The credentials, by provider.
    pub credentials: ProviderAuthenticationCredentials,
}

/// Provider credentials of an organization, without their secret parts.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderAuthentication {
    /// The id of the credentials.
    pub id: Uuid,
    /// The organization whose runs use them.
    pub organization_id: Uuid,
    /// Their name.
    pub name: String,
    /// What they are for, by provider.
    pub details: ProviderAuthenticationDetails,
    /// When they were registered.
    pub added_date: DateTime,
}

/// The provider credentials of an organization.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderAuthenticationList {
    /// The credentials.
    pub list: Vec<ProviderAuthentication>,
}

// ── Shared instance / catalog types ──────────────────────────────────────────

/// A machine type a provider offers.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceTypeInfo {
    /// The provider.
    pub provider: Provider,
    /// Its name, as the provider gives it.
    pub name: String,
    /// Its virtual CPUs.
    pub vcpu: u32,
    /// Its memory, in megabytes.
    pub memory_mb: u64,
    /// Its storage, in gigabytes.
    pub storage_gb: u64,
    /// Its CPU architecture, as the provider names it.
    pub arch: String,
    /// Whether its CPUs are dedicated rather than shared.
    pub dedicated_cpu: bool,
    /// What the provider tells of its CPU.
    pub info_cpu: String,
    /// The zones of the credentials where it is offered.
    pub available_zones: Vec<String>,
}

/// Machine types of a provider (`provider_instance_types`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceTypeList {
    /// The machine types.
    pub list: Vec<ProviderInstanceTypeInfo>,
}

/// A system image a provider offers.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderImageInfo {
    /// The provider.
    pub provider: Provider,
    /// Its id, as the provider gives it.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its CPU architecture, as the provider names it.
    pub arch: String,
    /// Its operating system.
    pub os: String,
    /// The version of its system.
    pub version: String,
    /// The zone it is offered in.
    pub zone: String,
}

/// System images of a provider (`provider_images`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderImageList {
    /// The images.
    pub list: Vec<ProviderImageInfo>,
}

// ── Instance status ───────────────────────────────────────────────────────────

/// A machine spawned on a provider for a run.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceInfo {
    /// The id of the machine.
    pub id: Uuid,
    /// The credentials it was spawned with.
    pub authentication_id: Uuid,
    /// Its id on the provider side.
    pub provider_instance_id: String,
    /// The provider.
    pub provider: Provider,
    /// Its machine type.
    pub instance_type: String,
    /// Its zone.
    pub zone: String,
    /// Its addresses.
    pub ip_addresses: Vec<String>,
    /// Its status, as the provider names it.
    pub status: String,
    /// When it was spawned.
    pub spawn_date: DateTime,
    /// When it was terminated, absent while it is up.
    pub terminate_date: Option<DateTime>,
    /// Execution run this instance was spawned for, if any.
    pub execution_run_id: Option<Uuid>,
    /// Actual provisioned root disk size, in MB. May differ from what the execution
    /// run requested.
    pub storage_mb: i64,
}

/// Machines spawned on providers.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceList {
    /// The machines.
    pub list: Vec<ProviderInstanceInfo>,
}

/// A page of machines.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceListRequest {
    /// How many entries to skip, none when absent.
    pub offset: Option<u32>,
    /// How many entries to give at most, the method's default when absent.
    pub limit: Option<u32>,
    /// Only machines spawned before this date.
    pub before: Option<DateTime>,
    /// The machines still up first.
    #[serde(default)]
    pub active_first: bool,
}

/// The machines of an organization to list, with the page.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceListOrganizationRequest {
    /// The organization.
    pub organization_id: Uuid,
    /// The page.
    pub options: ProviderInstanceListRequest,
}

// ── Resources and audit ───────────────────────────────────────────────────────

/// Kind of resource created on a provider account for a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ProviderResourceKind {
    /// A server.
    Server,
    /// A public address.
    Ip,
    /// A volume.
    Volume,
    /// A security group.
    SecurityGroup,
    /// A platform application running the worker (Clever Cloud).
    Application,
    /// A value this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// A resource created on a provider account for a run, and where its release stands.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderResource {
    /// The id of the resource.
    pub id: Uuid,
    /// The provider.
    pub provider: Provider,
    /// The credentials it was created with.
    pub authentication_id: Uuid,
    /// The run it was created for.
    pub execution_run_id: Uuid,
    /// Its zone.
    pub zone: String,
    /// What it is.
    pub kind: ProviderResourceKind,
    /// ID on the provider side.
    pub provider_resource_id: String,
    /// When it was created, or found.
    pub created_date: DateTime,
    /// Found on the account when checking nothing was left behind, rather than recorded when
    /// created (its creation response was lost).
    pub discovered: bool,
    /// When its release was asked for, absent until then.
    pub release_requested_date: Option<DateTime>,
    /// Set once the provider confirmed the resource no longer exists.
    pub released_date: Option<DateTime>,
    /// How many times its release was tried.
    pub release_attempts: u32,
    /// When its release was last tried, absent until then.
    pub last_release_attempt_date: Option<DateTime>,
    /// What the last try answered, absent when it did not fail.
    pub last_release_error: Option<String>,
    /// Its release keeps failing: pending for an hour or more, or failing 10 passes in a row.
    #[serde(default)]
    pub release_stuck: bool,
    /// Its spawn's release was closed by an Admin without the provider confirming it gone.
    #[serde(default)]
    pub released_by_hand: bool,
}

/// Resources created on provider accounts, latest first (`provider_resources_organization`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderResourceList {
    /// The resources.
    pub list: Vec<ProviderResource>,
}

/// A page of provider resources, and filters.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderResourceListRequest {
    /// How many entries to skip, none when absent.
    pub offset: Option<u32>,
    /// How many entries to give at most, the method's default when absent.
    pub limit: Option<u32>,
    /// Only resources created before this date.
    pub before: Option<DateTime>,
    /// Only the resources of this run.
    pub execution_run_id: Option<Uuid>,
    /// Only resources not released yet.
    #[serde(default)]
    pub unreleased_only: bool,
}

/// The provider resources of an organization to list, with the page.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderResourceListOrganizationRequest {
    /// The organization.
    pub organization_id: Uuid,
    /// The page and filters.
    pub options: ProviderResourceListRequest,
}

/// Why a provider API call was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ProviderCallOrigin {
    /// Listing instance types or images for a user.
    Catalog,
    /// Listing instance types and images to pick the instance of a run.
    Selection,
    /// Creating the instance of a run.
    Spawn,
    /// Deleting the resources of a run.
    Release,
    /// Looking for resources of a run left on the account after release.
    Sweep,
    /// Checking new credentials allow every call runs need, before registering them.
    PermissionCheck,
    /// Listing what the account holds, to find resources the platform has no record of.
    Reconciliation,
    /// A value this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// One HTTP request sent to a provider API with the organization's credentials. Credentials and
/// cloud-init user data are never kept.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderApiCall {
    /// The id of the call.
    pub id: Uuid,
    /// The organization whose credentials made it.
    pub organization_id: Uuid,
    /// The provider called.
    pub provider: Provider,
    /// `None` once the credentials were deleted along with their organization.
    pub authentication_id: Option<Uuid>,
    /// The run it was made for, absent when it was for none.
    pub execution_run_id: Option<Uuid>,
    /// User whose request led to the call, `None` when the API acted on its own.
    pub user_id: Option<Uuid>,
    /// Why it was made.
    pub origin: ProviderCallOrigin,
    /// What it did, as the API names it.
    pub operation: String,
    /// The HTTP method.
    pub method: HttpMethod,
    /// The URL called.
    pub url: String,
    /// The body sent, absent when there was none or it was not kept.
    pub request_body: Option<String>,
    /// `None` when no response was received.
    pub response_status: Option<u16>,
    /// Kept for calls changing the account and for failures, truncated to 16 KiB.
    pub response_body: Option<String>,
    /// What went wrong, absent when the call succeeded.
    pub error: Option<String>,
    /// When it was made.
    pub call_date: DateTime,
    /// How long it took, in milliseconds.
    pub duration_ms: u32,
}

/// Calls made to providers, latest first (`provider_api_calls_organization`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderApiCallList {
    /// The calls.
    pub list: Vec<ProviderApiCall>,
}

/// A page of provider calls, and filters.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderApiCallListRequest {
    /// How many entries to skip, none when absent.
    pub offset: Option<u32>,
    /// How many entries to give at most, the method's default when absent.
    pub limit: Option<u32>,
    /// Only calls made before this date.
    pub before: Option<DateTime>,
    /// Only the calls made for this run.
    pub execution_run_id: Option<Uuid>,
}

/// The provider calls of an organization to list, with the page.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderApiCallListOrganizationRequest {
    /// The organization.
    pub organization_id: Uuid,
    /// The page and filters.
    pub options: ProviderApiCallListRequest,
}

// ── Permission check ──────────────────────────────────────────────────────────

/// Whether credentials have a permission runs need.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ProviderPermissionStatus {
    /// They have it.
    Granted,
    /// They lack it.
    Missing,
    /// The provider gave no answer telling either way.
    Unverified,
    /// A value this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// One permission the credentials need, and whether they have it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderPermission {
    /// As the provider names it: an IAM action (`ec2:RunInstances`) on AWS, a permission set
    /// (`InstancesFullAccess`) on Scaleway.
    pub permission: String,
    /// Whether they have it.
    pub status: ProviderPermissionStatus,
    /// Provider message explaining a status other than granted.
    pub detail: Option<String>,
}

/// Whether credentials allow everything runs need, from listing the catalog to releasing
/// resources. Credentials are only registered when accepted with no permission missing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderPermissionReport {
    /// `false` when the provider refused the credentials outright in a zone, or could not be
    /// reached there.
    pub accepted: bool,
    /// Why the credentials were not accepted, one line per zone refused.
    pub error: Option<String>,
    /// The zones the credentials were refused in, or the provider could not be reached in.
    #[serde(default)]
    pub rejected_zones: Vec<String>,
    /// Over every zone checked: a permission missing in one zone is missing.
    pub permissions: Vec<ProviderPermission>,
}

impl ProviderPermissionReport {
    /// Permissions missing, the credentials can be registered when accepted and this is empty.
    pub fn missing(&self) -> Vec<&str> {
        self.permissions
            .iter()
            .filter(|permission| permission.status == ProviderPermissionStatus::Missing)
            .map(|permission| permission.permission.as_str())
            .collect()
    }
}

/// Why an Admin closes a release by hand.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ReleaseByHandRequest {
    /// Kept with the spawn: what was done, by whom outside Cadence.CI. 1 to 1000 characters.
    pub note: String,
}

/// What closing a release by hand did (`provider_spawn_released_by_hand`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ReleaseByHandOutcome {
    /// The provider confirmed everything gone: released as usual.
    Released,
    /// Moving forward (a server stopping): Cadence.CI goes on with it.
    InProgress,
    /// The provider rejected the credentials: closed without confirmation.
    Closed,
    /// Failed otherwise: nothing closed, Cadence.CI keeps trying.
    Failed,
}

/// The answer of `provider_spawn_released_by_hand`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ReleaseByHandResponse {
    /// What it did.
    pub outcome: ReleaseByHandOutcome,
    /// What failed, for `failed`.
    pub error: Option<String>,
}
