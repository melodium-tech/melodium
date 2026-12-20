use crate::{
    Arch, ArtifactEvidence, ArtifactState, CurrencyCode, DateTime, OsFamily, Provider,
    SpawnOfferBoot, StorageRequest, Uuid, VexStatus,
};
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

/// A run's inventory as Admins, Operators and core staff read it
/// (`GET /runs/{id}/inventory`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RunInventory {
    pub run_id: Uuid,
    pub organization_id: Uuid,
    pub group_id: Uuid,
    /// When the run started writing its records.
    pub written_date: DateTime,
    /// Kept until then at least, only ever extended.
    pub keep_until: DateTime,
    /// Locked on the bucket until then (Object Lock), none when not yet.
    pub locked_until: Option<DateTime>,
    pub machines: Vec<InventoryMachine>,
    /// What the machine reported, none without a report.
    pub engine: Option<InventoryEngine>,
    pub containers: Vec<InventoryContainer>,
    /// `compliance/inventory.json`, once written.
    pub document: Option<ComplianceDocument>,
    /// The signed provenance, once written (#146).
    pub provenance: Option<ComplianceDocument>,
    /// `compliance/vulnerabilities.json`, once written (#186): what was known of its
    /// vulnerabilities when it ended.
    #[serde(default)]
    pub vulnerabilities: Option<ComplianceDocument>,
    pub evidence: Vec<InventoryEvidence>,
    /// Why its machine was told not to launch it: something it reported was flagged (#148).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
    /// The SBOMs of what the run ran on (machine image, containers) and of what it built
    /// (evidence), with their latest scan (#185). The findings themselves:
    /// `GET /runs/{id}/vulnerabilities`.
    #[serde(default)]
    pub sboms: Vec<InventorySbom>,
    /// What changed on the machine and in its containers (#218): at `ready`, what the boot
    /// changed from the images; at `end`, what changed while the program ran. A listing that
    /// couldn't be compared, or wasn't sent, says why: it is not a sign that nothing changed.
    #[serde(default)]
    pub listings: Vec<InventoryListing>,
}

/// When a listing of packages was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum InventoryListingStage {
    /// Before the program, against the images.
    Ready,
    /// Once the program is over, against `ready`, as far as the program let it be seen.
    End,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// What a listing is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum InventoryListingSubject {
    Machine,
    Container,
    /// The containers left out of the listings.
    Containers,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// How a package differs from the listing before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum InventoryPackageChangeKind {
    Added,
    Removed,
    Changed,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// What an SBOM describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum InventorySbomKind {
    MachineImage,
    ContainerImage,
    Evidence,
    /// What the boot of a run added to its images.
    PlatformChanges,
    /// What was added while the run's program ran.
    ProgramChanges,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// Who listed what an SBOM holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum InventorySbomSource {
    /// The run's machine, before the run was launched.
    Machine,
    /// A machine the platform booted from the image to read it.
    PlatformMachine,
    /// The run's own program, as evidence.
    Program,
    /// A read of the image's disk from outside.
    Snapshot,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// How well an SBOM's components can be checked: anything but `exact` without findings is never
/// clean.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum InventoryCoverage {
    Exact,
    UpstreamOnly,
    /// Nothing about it can be checked.
    #[default]
    #[serde(rename = "none")]
    Uncovered,
    UnsupportedDistribution,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// Whether and how a finding's package was fixed, as the matcher says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum InventoryFindingStatus {
    Fixed,
    Affected,
    WillNotFix,
    FixDeferred,
    EndOfLife,
    UnderInvestigation,
    NotAffected,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// The changes of the machine or of a container at one moment of a run (#218).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryListing {
    pub stage: InventoryListingStage,
    /// The container's name, none for the machine itself and for the containers not listed.
    pub container: Option<String>,
    pub subject: InventoryListingSubject,
    /// False for a container the program started itself: all its packages are `added`.
    pub declared: bool,
    pub image: Option<String>,
    /// When the machine sent it, none when it didn't.
    pub collected_date: Option<DateTime>,
    /// Why nothing is known of its changes. With `changes`, why they may not be all.
    pub not_compared: Option<String>,
    /// The listings received: the boot sends one of each, more means something else sent some.
    pub reports: u32,
    pub changes: Vec<InventoryPackageChange>,
}

/// A package added, removed or changed in version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryPackageChange {
    pub change: InventoryPackageChangeKind,
    pub name: String,
    pub arch: Option<String>,
    /// The version there is now, none when removed.
    pub version: Option<String>,
    /// The version there was, none when added.
    pub previous_version: Option<String>,
}

/// An SBOM of a run (#185): what it describes, what matching can say of it, its latest scan.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventorySbom {
    pub id: Uuid,
    pub kind: InventorySbomKind,
    /// The provider's image id, the container's digest, or `{artifact}/{path}` for evidence.
    pub reference: String,
    pub source: InventorySbomSource,
    pub coverage: InventoryCoverage,
    pub component_count: u32,
    /// Components with neither purl nor CPE: not checked.
    pub unchecked_count: u32,
    /// None: not scanned yet.
    pub scan: Option<InventoryScan>,
    /// For evidence: the platform's latest report on it (#191), its download valid an hour.
    pub report: Option<ComplianceDocument>,
}

/// A scan's counts, the organization's VEX statements applied: suppressed findings count in
/// `suppressed` only.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryScan {
    pub scanned_date: DateTime,
    pub matcher: String,
    pub database_version: Option<String>,
    /// The malicious-packages catalog it was matched against (#222), when the matcher said.
    #[serde(default)]
    pub malicious_catalog_date: Option<DateTime>,
    /// Its distribution is no longer supported (#220): its vendor publishes no more advisories,
    /// so few or no findings doesn't mean safe.
    #[serde(default)]
    pub end_of_life: bool,
    /// Why it failed: no counts then.
    pub error: Option<String>,
    pub coverage: InventoryCoverage,
    pub critical: u32,
    pub high: u32,
    pub medium: u32,
    pub low: u32,
    pub unknown: u32,
    pub known_exploited: u32,
    pub malicious: u32,
    pub suppressed: u32,
}

/// A finding of an SBOM of a run (`GET /runs/{id}/vulnerabilities`). Ids,
/// versions, dates and the advisory's facts (#224): no advisory text, links to the sources instead.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryFinding {
    pub sbom_id: Uuid,
    pub vulnerability_id: String,
    pub package: String,
    pub purl: Option<String>,
    pub installed_version: Option<String>,
    pub fixed_version: Option<String>,
    pub severity: VulnerabilitySeverity,
    pub known_exploited: bool,
    pub malicious: bool,
    /// When a scan of the SBOM first found it: later than the build for a product that became
    /// affected after its release.
    pub first_seen_date: DateTime,
    /// The organization's VEX statement deciding it, if any (#193).
    pub vex: Option<InventoryVex>,
    /// Whether and how its package was fixed, as the matcher says (#224). None for malicious
    /// packages and older scans.
    #[serde(default)]
    pub status: Option<InventoryFindingStatus>,
    /// The feed it comes from.
    #[serde(default)]
    pub data_source: Option<InventoryDataSource>,
    /// The advisory's CVSS ratings, per source.
    #[serde(default)]
    pub cvss: Vec<InventoryCvss>,
    /// `CWE-787`...
    #[serde(default)]
    pub cwe_ids: Vec<String>,
    #[serde(default)]
    pub published_date: Option<DateTime>,
    #[serde(default)]
    pub last_modified_date: Option<DateTime>,
    /// The sources' own pages about it, to read the advisory where it is published.
    #[serde(default)]
    pub links: Vec<InventoryLink>,
    /// FIRST's EPSS of its CVE (#219), as of the last daily import.
    #[serde(default)]
    pub epss: Option<InventoryEpss>,
    /// Its CVE's id in ENISA's EU Vulnerability Database (#221): `EUVD-2021-34768`.
    #[serde(default)]
    pub euvd_id: Option<String>,
}

/// A CVE's EPSS (#219): the probability of its exploitation in the next 30 days.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryEpss {
    /// 0 to 1.
    pub score: f64,
    /// The share of scored CVEs with the same score or lower, 0 to 1.
    pub percentile: f64,
    /// The day it was scored, `YYYY-MM-DD`.
    pub score_date: String,
}

/// A feed of vulnerability advisories (#224).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryDataSource {
    /// The matcher's id: `ghsa`, `alpine`, `ubuntu`, `ossf-malicious-packages`...
    pub id: String,
    pub name: String,
    pub url: Option<String>,
}

/// The version of CVSS a rating follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[non_exhaustive]
pub enum CvssVersion {
    #[serde(rename = "2.0")]
    V2,
    #[serde(rename = "3.0")]
    V3_0,
    #[serde(rename = "3.1")]
    V3_1,
    #[serde(rename = "4.0")]
    V4,
    /// A value this version of the types doesn't know.
    #[serde(other)]
    Unknown,
}

/// A CVSS rating of an advisory by one source (#224).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryCvss {
    /// Who rated it: `nvd`, `ghsa`, `redhat`...
    pub source: String,
    pub version: CvssVersion,
    pub score: Option<f64>,
    pub vector: Option<String>,
}

/// A page about a vulnerability, on its source's site (#224).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryLink {
    /// The site: `NVD`, `CVE`, `OSV`, `GitHub`, `Ubuntu`, `Debian`, `Alpine`, `Red Hat`, `EUVD`.
    pub name: String,
    pub url: String,
}

/// A source of vulnerability data and its terms, for attribution (`GET /vulnerability-sources`,
/// #224).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VulnerabilitySource {
    pub id: String,
    pub name: String,
    pub url: Option<String>,
    /// As stated (`CC-BY-4.0`...); none when no statement was found.
    pub license: Option<String>,
    /// The page stating it, or the source's own page when none was found.
    pub terms_url: Option<String>,
    /// Where the license was read: `source` (the source's own page), `osv` (OSV's data sources
    /// page, for OSV's copy), `unconfirmed` (found, not read at the source); none when not found.
    pub stated_by: Option<String>,
    /// A notice the source asks for.
    pub notice: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VulnerabilitySourceList {
    pub sources: Vec<VulnerabilitySource>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryVex {
    pub statement_id: Uuid,
    /// OpenVEX's status: `not_affected` and `fixed` suppress.
    pub status: VexStatus,
    pub justification: Option<String>,
    pub suppressed: bool,
}

/// Which findings of a run to read: of one SBOM or all, from `offset`, at most `limit` (1,000
/// at most, 100 when absent).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryFindingsRequest {
    #[serde(default)]
    pub sbom: Option<Uuid>,
    #[serde(default)]
    pub offset: Option<u32>,
    #[serde(default)]
    pub limit: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryFindingPage {
    /// The run's SBOMs (or the one asked), in order, then by severity, highest first.
    pub findings: Vec<InventoryFinding>,
    pub offset: u32,
    pub total: u32,
}

/// Runs that used an SBOM with a vulnerability, and runs refused for it
/// (`GET /organizations/{id}/vulnerabilities/{id}/incident`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VulnerabilityIncident {
    pub vulnerability_id: String,
    /// Newest first.
    pub used: Vec<InventoryMatch>,
    /// Refused because of it (#187), newest first.
    pub refused: Vec<InventoryMatch>,
    /// More than 1,000 runs in one of the lists.
    pub truncated: bool,
}

/// The findings of the organization's runs whose records were written in a range
/// (`GET /organizations/{id}/vulnerabilities`), one entry per run and SBOM, with its
/// findings.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VulnerabilityExport {
    pub runs: Vec<VulnerabilityExportRun>,
    /// More than 5,000 runs in the range.
    pub truncated: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VulnerabilityExportRun {
    pub run_id: Uuid,
    pub written_date: DateTime,
    pub sboms: Vec<InventorySbom>,
    pub findings: Vec<InventoryFinding>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryMachine {
    pub spawn_id: Uuid,
    pub provider: Provider,
    pub credential_id: Uuid,
    pub credential_name: String,
    pub account: Option<String>,
    pub zone: String,
    pub instance_type: String,
    pub arch: Option<Arch>,
    pub vcpu: u32,
    pub memory_mb: u64,
    pub storage_mb: u64,
    pub boot_method: SpawnOfferBoot,
    pub server_id: String,
    pub ip_addresses: Vec<String>,
    pub hourly_price: Option<f64>,
    pub price_currency: Option<CurrencyCode>,
    pub spawn_attempt: u16,
    pub image_reference: String,
    pub image_label: Option<String>,
    /// The provider's id the image resolved to.
    pub image_id: Option<String>,
    pub os_family: Option<OsFamily>,
    pub os_distribution: Option<String>,
    pub os_version: Option<String>,
    pub spawned_date: DateTime,
    pub released_date: Option<DateTime>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryEngine {
    pub version: Option<String>,
    pub sha256: Option<String>,
    pub error: Option<String>,
    pub reported_date: DateTime,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryContainer {
    pub name: String,
    pub image: String,
    pub digest: Option<String>,
    pub other_digests: Vec<String>,
    pub platform: Option<String>,
    pub error: Option<String>,
}

/// A compliance file of the run on the reporting bucket.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ComplianceDocument {
    pub path: String,
    pub sha256: Option<String>,
    /// Valid an hour; none when the reporting bucket is unavailable.
    pub download: Option<StorageRequest>,
}

/// An evidence artifact of the run, at its stable address (`/artifacts/{run_id}/{name}`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryEvidence {
    pub artifact_id: Uuid,
    pub name: String,
    pub kind: ArtifactEvidence,
    pub state: ArtifactState,
}

/// Which runs of an organization to export (`GET /organizations/{id}/inventory`): those whose
/// compliance records were written from `from` (included) to `to` (excluded), at most 366 days.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryExportRequest {
    pub from: DateTime,
    pub to: DateTime,
    /// `json` when absent, or `csv`: one line per run.
    #[serde(default)]
    pub format: Option<InventoryExportFormat>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum InventoryExportFormat {
    Json,
    Csv,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryExport {
    /// Oldest first.
    pub runs: Vec<RunInventory>,
    /// More runs than an export holds (5,000) were in the range: export a shorter one from the
    /// last run's `written_date`.
    pub truncated: bool,
}

/// What to search runs by (`GET /organizations/{id}/inventory/search`, or `/inventory/search`
/// across organizations for core staff). Exactly one.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventorySearchRequest {
    /// A container image digest, `sha256:...`: the one a container was created from, or another
    /// registry digest of its image.
    #[serde(default)]
    pub digest: Option<String>,
    /// A machine image, by the provider's id it resolved to (a Scaleway image UUID, an AMI id).
    #[serde(default)]
    pub image: Option<String>,
    /// An engine build, by the SHA-256 of its binary.
    #[serde(default)]
    pub engine: Option<String>,
    /// A vulnerability (`CVE-...`, `GHSA-...`, `MAL-...`): runs that used an SBOM whose latest
    /// scan found it, environment and product (#185).
    #[serde(default)]
    pub cve: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventorySearchResult {
    /// Newest first.
    pub matches: Vec<InventoryMatch>,
    /// More than 1,000 runs matched.
    pub truncated: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InventoryMatch {
    pub run_id: Uuid,
    pub organization_id: Uuid,
    /// When the run's records were written, none when it has none.
    pub written_date: Option<DateTime>,
    /// What matched: the container's name, the machine's server id, or `engine`.
    pub matched: String,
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

/// An organization's vulnerability policy (`PUT /organizations/{id}/vulnerability-policy`, Admins):
/// a finding of an image its runs use matches when at least `min_severity`, known exploited if
/// `known_exploited_only`, with a fixed version if `fix_available`, and found `grace_days` ago
/// or more (`flag` only: notices go at once). Suppressed findings (VEX) never match. Findings in
/// what runs build (evidence) never flag: they are notified when the policy matches.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct VulnerabilityPolicyRequest {
    pub min_severity: VulnerabilitySeverity,
    #[serde(default)]
    pub known_exploited_only: bool,
    #[serde(default)]
    pub fix_available: bool,
    /// 0 to 365.
    pub grace_days: u32,
    pub action: VulnerabilityPolicyAction,
    /// Flags machine images and containers whose distribution is no longer supported (#220):
    /// `action` `flag` only.
    #[serde(default)]
    pub flag_end_of_life: bool,
    /// Only findings with an EPSS score of at least this (#219), 0 to 1; a finding without one
    /// never matches then.
    #[serde(default)]
    pub min_epss: Option<f64>,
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

/// Flags something as compromised (`POST /organizations/{id}/compliance-flags` for an
/// organization's Admins, `POST /inventory/flags` for core staff, for everyone).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewComplianceFlagRequest {
    pub kind: ComplianceFlagKind,
    pub value: String,
    /// Shown in the errors of the runs it refuses, 1 to 1,000 characters.
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ComplianceFlagList {
    /// Newest first: the organization's own, then those core staff set for everyone.
    pub flags: Vec<ComplianceFlag>,
}

/// Which runs a flag concerns: those that used it before it was flagged, and those it refused.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ComplianceFlagIncident {
    pub flag: ComplianceFlag,
    /// Runs that used it before it was flagged, newest first.
    pub used_before: Vec<InventoryMatch>,
    /// Runs refused because of it, newest first.
    pub refused: Vec<InventoryMatch>,
    /// More than 1,000 runs in one of the lists.
    pub truncated: bool,
}
