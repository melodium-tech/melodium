//! Names an organization gives to provider images, so that programs stay provider-neutral.

use crate::{DateTime, Provider, Uuid};
use serde::{Deserialize, Serialize};

/// How an aliased image is bootstrapped, so that a custom image doesn't need tagging.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ImageAliasBoot {
    /// It runs cloud-init at boot (Linux).
    #[default]
    CloudInit,
    /// It runs an SSH server accepting a key given at creation (#157, #158).
    Ssh,
}

/// What an alias names on one provider.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ImageAlias {
    /// The alias, as runs declare it in `image`.
    pub alias: String,
    /// The provider it names an image on.
    pub provider: Provider,
    /// What a spawn sends: a Scaleway image id or marketplace label, an AMI id.
    pub reference: String,
    /// How the image is bootstrapped.
    pub boot: ImageAliasBoot,
    /// The Admin who set it, absent once their account is removed.
    pub set_by_user_id: Option<Uuid>,
    /// When it was set.
    pub set_date: DateTime,
}

/// Sets what an alias names on a provider
/// (`PUT /organizations/{id}/image-aliases/{alias}/{provider}`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ImageAliasRequest {
    /// 1 to 1,024 bytes.
    pub reference: String,
    /// `cloud_init` when absent.
    #[serde(default)]
    pub boot: ImageAliasBoot,
}

/// The image aliases of an organization (`image_aliases`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ImageAliasList {
    /// By alias, then provider.
    pub aliases: Vec<ImageAlias>,
}
