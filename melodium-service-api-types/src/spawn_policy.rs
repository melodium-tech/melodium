use crate::{Arch, DateTime, Money, Provider, Uuid};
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

/// An organization's spawn policy: the active version, the latest versions, and warnings
/// recomputed against its current credentials.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyState {
    pub active: Option<SpawnPolicyVersion>,
    pub versions: Vec<SpawnPolicyVersion>,
    pub warnings: Vec<PolicyIssue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewSpawnPolicyVersion {
    pub document: SpawnPolicy,
}

/// A version just saved, with the warnings found.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyVersionSaved {
    pub version: SpawnPolicyVersion,
    pub warnings: Vec<PolicyIssue>,
}

/// Which version becomes active.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyActivation {
    pub number: u32,
}

/// How one spawn attempt of a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum SpawnDecisionOutcome {
    /// The provider created the machine.
    Spawned,
    /// The provider refused to create the offer tried; the next attempt, if any, tries another.
    SpawnFailed,
    /// Every offer was removed, by the needs or the policy.
    NoOffer,
    /// A `no_spawn` rule applied.
    NoSpawn,
    /// Every offer left was on credentials or zones at their limit of machines alive.
    LimitReached,
    /// Something failed on our side.
    PlatformError,
}

/// The offer an attempt tried. Prices as the provider gave them, never converted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnDecisionOffer {
    pub provider: Provider,
    pub credential_id: Uuid,
    pub zone: String,
    pub instance_type: String,
    pub image_id: String,
    pub arch: Arch,
    pub hourly_price: Option<f64>,
    pub price_currency: Option<PriceCurrency>,
}

/// One spawn attempt of a run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnDecision {
    pub id: Uuid,
    pub execution_run_id: Uuid,
    pub attempt: u8,
    /// None when the organization had no active policy.
    pub policy_version_id: Option<Uuid>,
    pub outcome: SpawnDecisionOutcome,
    pub chosen: Option<SpawnDecisionOffer>,
    /// Offers removed, per rule name, `limit:total`, `limit:credential` or `limit:zone`.
    pub removed: BTreeMap<String, u32>,
    pub spawn_error: Option<String>,
    pub evaluation_micros: u32,
    pub created_date: DateTime,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnDecisionList {
    pub list: Vec<SpawnDecision>,
}

/// A decision with the input it was taken on, as JSON text: the run's facts, the offers before
/// the policy and the machines alive.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnDecisionDetail {
    pub decision: SpawnDecision,
    pub input: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnDecisionListRequest {
    /// Decisions made before this date, latest first.
    pub before: Option<DateTime>,
    /// At most 100, 50 when absent.
    pub limit: Option<u32>,
    pub execution_run_id: Option<Uuid>,
}

/// What a run would declare, to test a policy version with: its tags and visibility, the run
/// that would start it, and its needs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyTestRequest {
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub public: bool,
    /// A run of the organization that would start this one: its chain counts for the rules.
    #[serde(default)]
    pub parent_run_id: Option<Uuid>,
    /// mCPU.
    pub cpu: u64,
    /// MB.
    pub memory: u64,
    /// MB.
    pub storage: u64,
    /// None when the run would declare none, as most programs do.
    #[serde(default)]
    pub arch: Option<Arch>,
    /// The image the run would declare: an alias of the organization (#151), a well-known name,
    /// or `scaleway:`/`aws:`/`clever_cloud:` with a reference. Any Linux when absent, Ubuntu LTS
    /// preferred among a provider's images.
    #[serde(default)]
    pub image: Option<String>,
    /// Whether the run would declare containers: only images running them fit.
    #[serde(default)]
    pub containers: bool,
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

/// An offer fitting the needs tested. Prices as the provider gave them, never converted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyTestOffer {
    pub provider: Provider,
    pub credential_id: Uuid,
    pub zone: String,
    pub instance_type: String,
    pub image_id: String,
    pub arch: Arch,
    pub boot: SpawnOfferBoot,
    pub vcpu: u32,
    pub memory_mb: u64,
    pub dedicated_cpu: bool,
    pub local_storage: bool,
    pub hourly_price: Option<f64>,
    /// None when the provider gives no price, or one in a currency policies don't know.
    pub price_currency: Option<PriceCurrency>,
}

/// An offer the policy removed, by a rule (its name), `limit:total`, `limit:credential` or
/// `limit:zone`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyTestRemoval {
    pub offer: SpawnPolicyTestOffer,
    pub removed_by: String,
}

/// What a run with the needs tested would get from a policy version, with the organization's
/// credentials and machines alive now. Nothing is stored but the provider calls.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyTestResult {
    /// Offers fitting the needs, before the policy.
    pub fitting: u32,
    /// Offers left, best first: a run would try the first `attempts` of them.
    pub ranking: Vec<SpawnPolicyTestOffer>,
    pub attempts: u8,
    pub removed: Vec<SpawnPolicyTestRemoval>,
    /// Names of the rules whose condition holds for the run.
    pub applied_rules: Vec<String>,
    /// The run error a run would get when it doesn't spawn.
    pub refusal: Option<String>,
}

/// How many of the organization's last decisions to replay a version against.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyReplayRequest {
    /// 1 to 500.
    pub last: u32,
    /// Decisions taken from this date included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<DateTime>,
    /// Decisions taken until this date excluded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<DateTime>,
}

/// What a decision chose, recorded or replayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum SpawnReplayChoice {
    /// An offer, the first one tried.
    Offer,
    NoSpawn,
    NoOffer,
    LimitReached,
}

/// Offers removed by a rule or limit, recorded and replayed, when the counts differ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnReplayRemoval {
    pub removed_by: String,
    pub recorded: u32,
    pub replayed: u32,
}

/// One past decision (the first attempt of a run) replayed against a version.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnReplayDecision {
    pub decision_id: Uuid,
    pub execution_run_id: Uuid,
    pub created_date: DateTime,
    /// The version the decision was taken with, none for the default procedure.
    pub policy_version_id: Option<Uuid>,
    pub recorded: SpawnReplayChoice,
    pub recorded_offer: Option<SpawnDecisionOffer>,
    pub replayed: SpawnReplayChoice,
    pub replayed_offer: Option<SpawnDecisionOffer>,
    /// The run error the replayed decision gives when it doesn't spawn.
    pub replayed_refusal: Option<String>,
    /// Only the rules and limits whose counts differ.
    pub removed: Vec<SpawnReplayRemoval>,
    /// Whether the choice or the removals differ.
    pub differs: bool,
    /// What the run's machine cost, and what the replayed offer would have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<SpawnReplayCost>,
}

/// Why a decision is not in the totals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SpawnReplayExclusion {
    /// The replay spawns nothing: not a saving.
    Refused,
    /// The run is still going.
    Unfinished,
    /// No recorded cost, or no price for the replayed offer.
    Unpriced,
    /// The recorded cost and the replayed price are in different currencies.
    OtherCurrency,
    #[serde(other)]
    Unknown,
}

/// The cost of the machines of one run, and of the replayed offer. Volumes and addresses are in
/// neither.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnReplayCost {
    /// Seconds the run executed, none while it goes.
    pub executed_seconds: Option<i64>,
    /// Seconds its machines existed: the time the replayed offer is billed for.
    pub machine_seconds: i64,
    /// Seconds its machines were billed.
    pub billed_seconds: i64,
    /// List cost of the machines, from the run's cost lines.
    pub recorded: Option<Money>,
    /// List cost of the replayed offer for `machine_seconds` under its billing rule; `recorded`
    /// when it is the machine that ran.
    pub projected: Option<Money>,
    /// None when the decision is in the totals.
    pub left_out: Option<SpawnReplayExclusion>,
}

/// The decisions compared in one currency.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnReplayTotal {
    pub recorded: Money,
    pub projected: Money,
    /// Projected less recorded: negative for a saving.
    pub difference: Money,
    pub decisions: u32,
}

/// How many decisions are not in the totals, by reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnReplayExclusions {
    pub refused: u32,
    pub unfinished: u32,
    pub unpriced: u32,
    pub other_currency: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SpawnPolicyReplay {
    /// Latest first.
    pub decisions: Vec<SpawnReplayDecision>,
    /// How many differ.
    pub changed: u32,
    /// Decisions left out because their input can't be read (taken before the decision could
    /// be, on an error on our side).
    pub skipped: u32,
    /// Recorded and projected costs, one entry per currency.
    #[serde(default)]
    pub totals: Vec<SpawnReplayTotal>,
    /// The replayed decisions left out of the totals.
    #[serde(default)]
    pub left_out: SpawnReplayExclusions,
}
