use crate::{Arch, DateTime, Provider, Uuid};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One version of an organization's spawn policy, as written by its admins.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(deny_unknown_fields)]
pub struct SpawnPolicy {
    /// Document version, 1. A later version is a new shape, never a silent change.
    pub version: u32,
    #[serde(default)]
    pub ranking: Ranking,
    /// Order between currencies for `cheapest`: prices are never converted.
    #[serde(default = "default_currencies")]
    pub currencies: Vec<PriceCurrency>,
    /// Offers tried, in order, when the provider refuses to create one: 1 to 3.
    #[serde(default = "default_attempts")]
    pub attempts: u8,
    /// Machines alive at once. A credential or zone at its limit drops out of the decision.
    #[serde(default)]
    pub max_active_spawns: Option<SpawnLimits>,
    /// At most 64.
    #[serde(default)]
    pub rules: Vec<SpawnRule>,
    /// The port workers listen on (Scaleway, AWS).
    #[serde(default)]
    pub worker_port: WorkerPort,
}

pub fn default_currencies() -> Vec<PriceCurrency> {
    vec![PriceCurrency::Eur, PriceCurrency::Usd]
}

pub fn default_attempts() -> u8 {
    3
}

/// The port a worker listens on, on Scaleway and AWS. On Clever Cloud the engine always dials
/// the port Clever Cloud's proxies redirect to the worker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum WorkerPort {
    /// One drawn per spawn between 20000 and 32767, so that scanners don't find workers on a
    /// known port.
    #[default]
    Random,
    /// 3520, for engines behind an outbound firewall.
    Fixed,
}

/// How the offers left after the rules are ordered, after the `prefer` rules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum Ranking {
    /// Lowest hourly price first within a currency, offers without a price last.
    #[default]
    Cheapest,
    /// Smallest machine fitting the run first.
    Smallest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub enum PriceCurrency {
    #[serde(rename = "EUR")]
    Eur,
    #[serde(rename = "USD")]
    Usd,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(deny_unknown_fields)]
pub struct SpawnLimits {
    #[serde(default)]
    pub total: Option<u32>,
    /// By credential, over all its zones.
    #[serde(default)]
    pub per_credential: BTreeMap<Uuid, u32>,
    /// By credential, then zone (#175): providers count their quotas by zone (Scaleway) or region
    /// (AWS, whose zones are regions).
    #[serde(default)]
    pub per_zone: BTreeMap<Uuid, BTreeMap<String, u32>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(deny_unknown_fields)]
pub struct SpawnRule {
    /// Unique in the policy, shown in refusals and decisions.
    pub name: String,
    /// Absent: applies to every run.
    #[serde(default)]
    pub when: RunCondition,
    /// Under its own key: serde doesn't support `deny_unknown_fields` with `flatten`.
    pub effect: RuleEffect,
}

/// Which runs a rule applies to. Every given field must hold, each holding when some run of the
/// chain (the run, the run that started it, and so on) satisfies it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(deny_unknown_fields)]
pub struct RunCondition {
    /// For each tag, some run of the chain holds it.
    #[serde(default)]
    pub tags: Vec<String>,
    /// For each tag, some run of the chain lacks it.
    #[serde(default)]
    pub missing_tags: Vec<String>,
    /// Some run of the chain is public (`true`) or private (`false`).
    #[serde(default)]
    pub public: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RuleEffect {
    /// Offers not matching are removed.
    Only(OfferSelector),
    /// Offers matching are removed.
    Exclude(OfferSelector),
    /// Matching offers come first; an earlier `prefer` rule wins over a later one.
    Prefer(OfferSelector),
    /// The run doesn't spawn, with this text as the reason. Clusters are unaffected.
    NoSpawn(String),
}

/// Which offers. Every given field must match; a list matches when any of its entries does.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(deny_unknown_fields)]
pub struct OfferSelector {
    #[serde(default)]
    pub providers: Vec<Provider>,
    #[serde(default)]
    pub credentials: Vec<Uuid>,
    /// Patterns: letters, digits, `.`, `_`, `-` and at most one `*`.
    #[serde(default)]
    pub zones: Vec<String>,
    /// ISO 3166-1 alpha-2, from the zone, or a group: `EU` for the member states, `EEA` for the
    /// EEA and Switzerland. A zone without a known country never matches.
    #[serde(default)]
    pub countries: Vec<String>,
    /// Patterns, as for zones.
    #[serde(default)]
    pub instance_types: Vec<String>,
    /// Only acts when the run declares no arch.
    #[serde(default)]
    pub archs: Vec<Arch>,
    /// How the machine gets its boot values. Excluding `ssh` keeps every machine closed to
    /// inbound SSH.
    #[serde(default)]
    pub boot_methods: Vec<SpawnOfferBoot>,
    #[serde(default)]
    pub dedicated_cpu: Option<bool>,
    #[serde(default)]
    pub local_storage: Option<bool>,
    #[serde(default)]
    pub max_vcpu: Option<u32>,
    #[serde(default)]
    pub max_memory_mb: Option<u64>,
    /// A cap per currency, compared in the offer's own currency.
    #[serde(default)]
    pub max_hourly_price: BTreeMap<PriceCurrency, f64>,
    #[serde(default)]
    pub unknown_price: UnknownPrice,
}

impl OfferSelector {
    /// Whether no field is given, so that it matches every offer.
    pub fn is_empty(&self) -> bool {
        self == &OfferSelector::default()
    }
}

/// How `max_hourly_price` treats an offer without a price, or priced in a currency the cap
/// doesn't list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum UnknownPrice {
    #[default]
    NoMatch,
    Match,
}

/// Something worth knowing about a policy that doesn't make it invalid.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PolicyIssue {
    /// The rule's name, none for a setting.
    pub rule: Option<String>,
    /// Path of the field, such as `effect.only.countries`.
    pub field: String,
    pub message: String,
}

/// One stored version of a spawn policy.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyVersion {
    pub id: Uuid,
    pub number: u32,
    pub document: SpawnPolicy,
    pub created_by_user_id: Option<Uuid>,
    pub created_date: DateTime,
}

/// A version just saved, with the warnings found.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyVersionSaved {
    pub version: SpawnPolicyVersion,
    pub warnings: Vec<PolicyIssue>,
}

/// How a machine gets its boot values, named after what executes its boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum SpawnOfferBoot {
    /// cloud-init runs the user data, and the machine fetches its boot values with a single-use
    /// token. No inbound SSH.
    CloudInit,
    /// A Clever Cloud application runs the worker, which fetches its boot values with a
    /// single-use token. No inbound SSH.
    CleverCloudApp,
    /// The API pushes the boot values and script over SSH, with a key made for the spawn: TCP 22
    /// is open during the push. Exclude it to keep every machine closed to inbound SSH.
    Ssh,
}

impl std::fmt::Display for SpawnOfferBoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SpawnOfferBoot::CloudInit => "cloud_init",
            SpawnOfferBoot::CleverCloudApp => "clever_cloud_app",
            SpawnOfferBoot::Ssh => "ssh",
        })
    }
}
