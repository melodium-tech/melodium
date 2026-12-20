use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// An image whose packages the API asks for: `machine_image`, the machine's own system, or
/// `container:{name}`, the image of the run's container `name`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum SbomWanted {
    MachineImage,
    Container(String),
}

impl From<SbomWanted> for String {
    fn from(wanted: SbomWanted) -> String {
        match wanted {
            SbomWanted::MachineImage => "machine_image".to_string(),
            SbomWanted::Container(name) => format!("container:{name}"),
        }
    }
}

impl TryFrom<String> for SbomWanted {
    type Error = String;
    fn try_from(value: String) -> Result<Self, String> {
        if value == "machine_image" {
            Ok(Self::MachineImage)
        } else if let Some(name) = value.strip_prefix("container:") {
            Ok(Self::Container(name.to_string()))
        } else {
            Err(format!(
                "`{value}` is neither `machine_image` nor `container:` and a name"
            ))
        }
    }
}

/// What can be flagged as compromised (#148).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ComplianceFlagKind {
    /// A container image digest, `sha256:...`: matches the digest a container was created from
    /// and its image's other registry digests.
    ContainerDigest,
    /// A machine image, by the provider's id it resolves to (a Scaleway image UUID, an AMI id).
    MachineImage,
    /// An engine build, by the SHA-256 of its binary.
    EngineBuild,
}

/// Something flagged as compromised: runs whose machine reports it are refused before their
/// engine starts.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ComplianceFlag {
    pub id: Uuid,
    /// None: flagged by core staff, for every organization.
    pub organization_id: Option<Uuid>,
    pub kind: ComplianceFlagKind,
    pub value: String,
    pub reason: String,
    pub flagged_by_user_id: Option<Uuid>,
    pub flagged_date: DateTime,
    pub removed_date: Option<DateTime>,
    /// Who raised it: a person, the organization's policy, or an advisory (#187).
    #[serde(default)]
    pub origin: ComplianceFlagOrigin,
    /// The finding behind a `policy` or `advisory` flag.
    #[serde(default)]
    pub vulnerability_id: Option<String>,
}

/// Who raised a flag (#187).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ComplianceFlagOrigin {
    /// An organization's Admin, or core staff.
    #[default]
    Manual,
    /// The organization's vulnerability policy, from a finding; lifted by the platform when a
    /// later scan no longer has it.
    Policy,
    /// A malicious package found in the image (#184).
    Advisory,
}

/// A finding's severity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum VulnerabilitySeverity {
    Unknown,
    Low,
    Medium,
    High,
    Critical,
}

/// What a policy does with the findings it matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum VulnerabilityPolicyAction {
    /// Flag the image (machine image, container) its runs use: runs on it are refused.
    Flag,
    /// Tell the organization's Admins, once per image and vulnerability; flag nothing.
    Notify,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VulnerabilityPolicy {
    pub organization_id: Uuid,
    pub min_severity: VulnerabilitySeverity,
    pub known_exploited_only: bool,
    pub fix_available: bool,
    pub grace_days: u32,
    pub action: VulnerabilityPolicyAction,
    pub created_by_user_id: Option<Uuid>,
    pub created_date: DateTime,
    pub updated_by_user_id: Option<Uuid>,
    pub updated_date: DateTime,
    #[serde(default)]
    pub flag_end_of_life: bool,
    #[serde(default)]
    pub min_epss: Option<f64>,
}
