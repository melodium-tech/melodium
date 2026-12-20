use crate::{DateTime, Uuid};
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
    #[serde(alias = "scw")]
    Scaleway,
    #[serde(rename = "amazon", alias = "aws")]
    Aws,
    #[serde(alias = "cc")]
    CleverCloud,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceIdentifier {
    pub provider: Provider,
    pub id: Uuid,
}

// ── Instance status ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceInfo {
    pub id: Uuid,
    pub authentication_id: Uuid,
    pub provider_instance_id: String,
    pub provider: Provider,
    pub instance_type: String,
    pub zone: String,
    pub ip_addresses: Vec<String>,
    pub status: String,
    pub spawn_date: DateTime,
    pub terminate_date: Option<DateTime>,
    /// Execution run this instance was spawned for, if any.
    pub execution_run_id: Option<Uuid>,
    /// Actual provisioned root disk size, in MB. May differ from what the execution
    /// run requested.
    pub storage_mb: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProviderInstanceList {
    pub list: Vec<ProviderInstanceInfo>,
}
