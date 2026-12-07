//! Scans of what programs build: a CycloneDX SBOM and a vulnerability report, made by Trivy and
//! pushed as evidence (see `cicd/steps::scanStep`).

use crate::{artifact::*, cache::*};
use melodium_core::{executive::*, *};
use melodium_macro::{mel_data, mel_function};
use process_mel::command::*;

/// Trivy release used by default to scan, as a multi-architecture image pinned by its digest.
pub const TRIVY_IMAGE: &str = "docker.io/aquasec/trivy:0.77.0@sha256:6c905f47039ccead7e05e9c452b9a880e02d5a410d7eb6b70fa71fd9f7f54a36";

/// Name of the vulnerability report in the directory of a scan.
const REPORT: &str = "vulnerabilities.json";
/// Name of the SBOM in the directory of a scan.
const SBOM: &str = "sbom.cdx.json";
/// Name of the ignore file in the directory of a scan.
const IGNORE: &str = "trivyignore.yaml";

/// What a scan looks at: a directory, a file, or a container image archive, at a path of the
/// volume of the scan.
///
/// - `|directory` is scanned for the dependencies its lock files and manifests declare
///   (`Cargo.lock`, `package-lock.json`, `go.mod`, `requirements.txt`...), as a source tree or
///   a directory of built files;
/// - `|file` is a single built file, such as a binary, whose embedded dependency information is
///   read: Go binaries carry it, Rust binaries when built with `cargo auditable build`;
/// - `|image_archive` is a container image saved as an archive (`docker save`, `podman save`,
///   `buildah push ... oci-archive:`), whose operating system packages and application
///   dependencies are scanned.
#[mel_data(
    traits (PartialEquality Serialize Deserialize Display ToString)
)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScanTarget {
    pub kind: String,
    pub path: String,
}

impl ToString for ScanTarget {
    fn to_string(&self) -> String {
        format!("{} {}", self.kind, self.path)
    }
}

impl Display for ScanTarget {
    fn display(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", ToString::to_string(self))
    }
}

/// Return a scan target of the directory at `path` of the volume of the scan.
#[mel_function]
pub fn directory(path: string) -> ScanTarget {
    ScanTarget {
        kind: "directory".to_string(),
        path,
    }
}

/// Return a scan target of the file at `path` of the volume of the scan, such as a binary.
#[mel_function]
pub fn file(path: string) -> ScanTarget {
    ScanTarget {
        kind: "file".to_string(),
        path,
    }
}

/// Return a scan target of the container image archive at `path` of the volume of the scan.
#[mel_function]
pub fn image_archive(path: string) -> ScanTarget {
    ScanTarget {
        kind: "image".to_string(),
        path,
    }
}

/// Severity of vulnerabilities, from `|low()` to `|critical()`.
///
/// A scan failing on a severity fails on vulnerabilities of that severity and above.
#[mel_data(
    traits (PartialEquality Serialize Deserialize Display ToString)
)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Severity(pub String);

impl ToString for Severity {
    fn to_string(&self) -> String {
        self.0.clone()
    }
}

impl Display for Severity {
    fn display(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Severities in increasing order, as Trivy names them.
const SEVERITIES: [&str; 4] = ["LOW", "MEDIUM", "HIGH", "CRITICAL"];

impl Severity {
    /// Trivy names of this severity and the ones above, as `--severity` takes them.
    fn and_above(&self) -> String {
        let from = SEVERITIES
            .iter()
            .position(|severity| *severity == self.0)
            .unwrap_or(0);
        SEVERITIES[from..].join(",")
    }
}

/// Return the critical severity.
#[mel_function]
pub fn critical() -> Severity {
    Severity("CRITICAL".to_string())
}

/// Return the high severity.
#[mel_function]
pub fn high() -> Severity {
    Severity("HIGH".to_string())
}

/// Return the medium severity.
#[mel_function]
pub fn medium() -> Severity {
    Severity("MEDIUM".to_string())
}

/// Return the low severity.
#[mel_function]
pub fn low() -> Severity {
    Severity("LOW".to_string())
}

/// Vulnerability left out of a scan, with the reason.
///
/// `id` is the identifier of the vulnerability as scanners give it (`CVE-2024-3094`,
/// `GHSA-xxxx-xxxx-xxxx`, `RUSTSEC-2024-0001`). The vulnerability is left out of the findings a
/// scan fails on, and kept in its report as suppressed, with `reason`, so the report shows what
/// was decided and why.
#[mel_data(
    traits (PartialEquality Serialize Deserialize Display ToString)
)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ignored {
    pub id: String,
    pub reason: String,
}

impl ToString for Ignored {
    fn to_string(&self) -> String {
        format!("{}: {}", self.id, self.reason)
    }
}

impl Display for Ignored {
    fn display(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", ToString::to_string(self))
    }
}

/// Return the vulnerability `id` left out of a scan, for `reason`.
#[mel_function]
pub fn ignored(id: string, reason: string) -> Ignored {
    Ignored { id, reason }
}

/// Return the Trivy image used by default to scan, pinned by its digest.
///
/// It is the image of the scanner container a runner declares, such as
/// `|container("scanner", 1000, 1000, 2000, _, [|mount("data", "/mnt/data")], |trivy_image(), _)`,
/// so whatever spawns the runner records the digest it ran.
#[mel_function]
pub fn trivy_image() -> string {
    TRIVY_IMAGE.to_string()
}

/// Joins relative `parts` under `base`, without doubled or trailing separators.
fn join(base: &str, parts: &[&str]) -> String {
    let mut joined = base.trim_end_matches('/').to_string();
    for part in parts {
        let part = part.trim_matches('/');
        if !part.is_empty() {
            joined.push('/');
            joined.push_str(part);
        }
    }
    joined
}

/// Path, in the volume of a scan, of its ignore file.
fn ignore_path(output: &str, name: &str) -> String {
    join("", &[output, name, IGNORE])
        .trim_start_matches('/')
        .to_string()
}

/// Trivy ignore file of `ignore`, in YAML, each reason as its statement.
fn ignore_file(ignore: &[Ignored]) -> String {
    if ignore.is_empty() {
        return "vulnerabilities: []\n".to_string();
    }
    // JSON strings are YAML double-quoted scalars, so ids and reasons never need more escaping.
    let quote = |text: &str| serde_json::Value::String(text.to_string()).to_string();
    let mut file = "vulnerabilities:\n".to_string();
    for ignored in ignore {
        file.push_str(&format!(
            "  - id: {}\n    statement: {}\n",
            quote(&ignored.id),
            quote(&ignored.reason)
        ));
    }
    file
}

/// Commands of a scan: the vulnerability report in JSON, every package listed, then the
/// CycloneDX SBOM converted from it.
fn commands(
    target: &ScanTarget,
    mount_point: &str,
    output: &str,
    name: &str,
    cache: Option<&Cache>,
) -> Vec<Command> {
    let directory = join(mount_point, &[output, name]);
    let report = join(&directory, &[REPORT]);
    let mode = match target.kind.as_str() {
        "file" => "rootfs",
        "image" => "image",
        _ => "fs",
    };

    let mut arguments = vec![mode.to_string()];
    if let Some(cache) = cache {
        arguments.push("--cache-dir".to_string());
        arguments.push(join(mount_point, &[&cache.path]));
    }
    arguments.extend(
        [
            "--no-progress",
            "--scanners",
            "vuln",
            "--ignorefile",
            &join(&directory, &[IGNORE]),
            "--show-suppressed",
            "--format",
            "json",
            "--output",
            &report,
        ]
        .map(String::from),
    );
    if target.kind == "image" {
        arguments.push("--input".to_string());
    }
    arguments.push(join(mount_point, &[&target.path]));

    vec![
        Command {
            command: "trivy".to_string(),
            arguments,
        },
        Command {
            command: "trivy".to_string(),
            arguments: [
                "convert",
                "--format",
                "cyclonedx",
                "--output",
                &join(&directory, &[SBOM]),
                &report,
            ]
            .map(String::from)
            .to_vec(),
        },
    ]
}

/// Command showing the findings of a scan, failing when one is of `fail_on` or above.
fn gate_commands(
    fail_on: Option<&Severity>,
    mount_point: &str,
    output: &str,
    name: &str,
) -> Vec<Command> {
    let directory = join(mount_point, &[output, name]);
    let mut arguments: Vec<String> = [
        "convert",
        "--format",
        "table",
        "--ignorefile",
        &join(&directory, &[IGNORE]),
    ]
    .map(String::from)
    .to_vec();
    if let Some(fail_on) = fail_on {
        arguments.extend(["--severity".to_string(), fail_on.and_above()]);
        arguments.extend(["--exit-code".to_string(), "1".to_string()]);
    }
    arguments.push(join(&directory, &[REPORT]));
    vec![Command {
        command: "trivy".to_string(),
        arguments,
    }]
}

/// Evidence a scan pushes: its SBOM as `{name}-sbom` and its vulnerability report as
/// `{name}-vulnerabilities`.
fn evidence_of(filesystem: &str, output: &str, name: &str) -> Vec<Artifact> {
    let directory = join("", &[output, name])
        .trim_start_matches('/')
        .to_string();
    vec![
        Artifact {
            filesystem: Some(filesystem.to_string()),
            path: join(&directory, &[SBOM]),
            name: format!("{name}-sbom"),
            file: true,
            evidence: Some("sbom".to_string()),
        },
        Artifact {
            filesystem: Some(filesystem.to_string()),
            path: join(&directory, &[REPORT]),
            name: format!("{name}-vulnerabilities"),
            file: true,
            evidence: Some("vulnerability_report".to_string()),
        },
    ]
}

/// Return the path, in the volume of a scan, of its ignore file.
///
/// ℹ️ This function is not aimed to be used directly, see `cicd/steps::scanStep`.
#[mel_function]
pub fn scan_ignore_path(output: string, name: string) -> Option<string> {
    Some(ignore_path(&output, &name))
}

/// Return the Trivy ignore file of `ignore`, in YAML, each reason as its statement.
///
/// ℹ️ This function is not aimed to be used directly, see `cicd/steps::scanStep`.
#[mel_function]
pub fn scan_ignore_file(ignore: Vec<Ignored>) -> string {
    ignore_file(&ignore)
}

/// Return the commands of a scan: the vulnerability report in JSON, every package listed, then
/// the CycloneDX SBOM converted from it.
///
/// ℹ️ This function is not aimed to be used directly, see `cicd/steps::scanStep`.
#[mel_function]
pub fn scan_commands(
    target: ScanTarget,
    mount_point: string,
    output: string,
    name: string,
    cache: Option<Cache>,
) -> Vec<Command> {
    commands(&target, &mount_point, &output, &name, cache.as_ref())
}

/// Return the command showing the findings of a scan, failing when one is of `fail_on` or above.
///
/// ℹ️ This function is not aimed to be used directly, see `cicd/steps::scanStep`.
#[mel_function]
pub fn scan_gate_commands(
    fail_on: Option<Severity>,
    mount_point: string,
    output: string,
    name: string,
) -> Vec<Command> {
    gate_commands(fail_on.as_ref(), &mount_point, &output, &name)
}

/// Return the evidence a scan pushes: its SBOM as `{name}-sbom` and its vulnerability report as
/// `{name}-vulnerabilities`.
///
/// ℹ️ This function is not aimed to be used directly, see `cicd/steps::scanStep`.
#[mel_function]
pub fn scan_evidence(filesystem: string, output: string, name: string) -> Vec<Artifact> {
    evidence_of(&filesystem, &output, &name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(command: &Command) -> String {
        format!("{} {}", command.command, command.arguments.join(" "))
    }

    fn target(kind: &str, path: &str) -> ScanTarget {
        ScanTarget {
            kind: kind.to_string(),
            path: path.to_string(),
        }
    }

    #[test]
    fn each_target_kind_has_its_trivy_mode() {
        let image = commands(
            &target("image", "build/image.tar"),
            "/mnt/data",
            "scans",
            "image",
            None,
        );
        assert_eq!(
            arguments(&image[0]),
            "trivy image --no-progress --scanners vuln \
             --ignorefile /mnt/data/scans/image/trivyignore.yaml --show-suppressed \
             --format json --output /mnt/data/scans/image/vulnerabilities.json \
             --input /mnt/data/build/image.tar"
        );
        assert_eq!(
            arguments(&image[1]),
            "trivy convert --format cyclonedx --output /mnt/data/scans/image/sbom.cdx.json \
             /mnt/data/scans/image/vulnerabilities.json"
        );

        let cache = Cache {
            filesystem: Some("data".to_string()),
            path: "trivy".to_string(),
            name: "trivy".to_string(),
        };
        let file = commands(
            &target("file", "target/release/tool"),
            "/mnt/data/",
            "/scans/",
            "tool",
            Some(&cache),
        );
        assert!(arguments(&file[0])
            .starts_with("trivy rootfs --cache-dir /mnt/data/trivy --no-progress --scanners vuln"));
        assert!(arguments(&file[0]).ends_with(" /mnt/data/target/release/tool"));

        let directory = commands(
            &target("directory", "src"),
            "/mnt/data",
            "scans",
            "src",
            None,
        );
        assert!(arguments(&directory[0]).starts_with("trivy fs --no-progress"));
        assert!(arguments(&directory[0]).ends_with(" /mnt/data/src"));
    }

    #[test]
    fn the_gate_fails_from_the_severity_up() {
        let high = Severity("HIGH".to_string());
        let gate = gate_commands(Some(&high), "/mnt/data", "scans", "tool");
        assert_eq!(
            arguments(&gate[0]),
            "trivy convert --format table --ignorefile /mnt/data/scans/tool/trivyignore.yaml \
             --severity HIGH,CRITICAL --exit-code 1 /mnt/data/scans/tool/vulnerabilities.json"
        );
        let shown = gate_commands(None, "/mnt/data", "scans", "tool");
        assert!(!arguments(&shown[0]).contains("--exit-code"));
        assert_eq!(
            Severity("LOW".to_string()).and_above(),
            "LOW,MEDIUM,HIGH,CRITICAL"
        );
        assert_eq!(Severity("CRITICAL".to_string()).and_above(), "CRITICAL");
    }

    #[test]
    fn ignore_files_quote_what_they_are_given() {
        assert_eq!(ignore_file(&[]), "vulnerabilities: []\n");
        assert_eq!(
            ignore_file(&[Ignored {
                id: "CVE-2024-0001".to_string(),
                reason: "not reachable: \"parse\" is never called\nsee #12".to_string()
            }]),
            "vulnerabilities:\n  - id: \"CVE-2024-0001\"\n    \
             statement: \"not reachable: \\\"parse\\\" is never called\\nsee #12\"\n"
        );
        assert_eq!(ignore_path("scans", "tool"), "scans/tool/trivyignore.yaml");
    }

    #[test]
    fn evidence_names_follow_the_scan() {
        let evidence = evidence_of("data", "scans", "tool");
        assert_eq!(evidence[0].name, "tool-sbom");
        assert_eq!(evidence[0].path, "scans/tool/sbom.cdx.json");
        assert_eq!(evidence[0].evidence.as_deref(), Some("sbom"));
        assert_eq!(evidence[1].name, "tool-vulnerabilities");
        assert_eq!(evidence[1].path, "scans/tool/vulnerabilities.json");
        assert_eq!(
            evidence[1].evidence.as_deref(),
            Some("vulnerability_report")
        );
    }
}
