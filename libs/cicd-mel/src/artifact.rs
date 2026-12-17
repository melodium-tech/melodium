//! Run artifacts of steps, pushed once their commands succeed.

use melodium_core::{executive::*, *};
use melodium_macro::{mel_data, mel_function, mel_treatment};

/// Run artifact of a step: what is at `path` of the volume `filesystem` of the step, or of the
/// local file system of the engine running it when `filesystem` is none, pushed to
/// api.melodium.tech as the artifact `name` of the run once the commands of the step succeed
/// (see `work/artifact`).
///
/// It is a directory, its files kept at their paths in it, or a single file when `file`.
/// With an `evidence` kind, it is a single file kept as evidence about the software the run
/// builds (see `work/artifact::pushEvidence`).
#[mel_data(
    traits (PartialEquality Serialize Deserialize Display ToString)
)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Artifact {
    pub filesystem: Option<String>,
    pub path: String,
    pub name: String,
    pub file: bool,
    /// Kind of evidence, none for an ordinary artifact.
    #[serde(default)]
    pub evidence: Option<String>,
}

impl ToString for Artifact {
    fn to_string(&self) -> String {
        let place = match &self.filesystem {
            Some(filesystem) => format!("{} ({filesystem}:{})", self.name, self.path),
            None => format!("{} ({})", self.name, self.path),
        };
        match &self.evidence {
            Some(evidence) => format!("{place}, {evidence} evidence"),
            None => place,
        }
    }
}

impl Display for Artifact {
    fn display(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", ToString::to_string(self))
    }
}

/// Return an artifact of the files of the directory at `path` of the volume `filesystem`,
/// under `name`.
///
/// `filesystem` none is the local file system of the engine running the step, for steps run
/// by its local executor (`executor_name` none).
#[mel_function]
pub fn artifact(filesystem: Option<string>, path: string, name: string) -> Artifact {
    Artifact {
        filesystem,
        path,
        name,
        file: false,
        evidence: None,
    }
}

/// Return an artifact of the file at `path` of the volume `filesystem`, under `name`, its
/// stable address giving the file itself.
#[mel_function]
pub fn artifact_file(filesystem: Option<string>, path: string, name: string) -> Artifact {
    Artifact {
        filesystem,
        path,
        name,
        file: true,
        evidence: None,
    }
}

/// Return an artifact of the file at `path` of the volume `filesystem`, under `name`, kept as
/// evidence of `kind` about the software the run builds.
///
/// `kind` is one of `sbom` (CycloneDX or SPDX JSON, checked by api.melodium.tech),
/// `vex` (OpenVEX or CycloneDX VEX JSON, checked too, see
/// `cicd/steps::checkVulnerabilities`), `vulnerability_report`, `test_report`, `license_report` and `other`. Evidence is always
/// locked, kept at least as long as the compliance records of the run, and listed in the
/// provenance api.melodium.tech signs for the run (see `work/artifact::pushEvidence`). Like
/// `|artifact_file`, its stable address gives the file itself.
///
/// Steps push it once their commands succeed, as other artifacts, so a program can keep as
/// evidence the reports its own tools produce, such as test reports or an SBOM.
///
/// ## SBOMs
///
/// The SBOM is the claim of the program about what it built: the program makes it with the tool
/// that fits its technology, as commands of an ordinary step, and pushes it as `sbom` evidence.
/// api.melodium.tech matches it against known vulnerabilities, so the vulnerability report is the
/// one of the platform, not one the run makes.
///
/// Any CycloneDX or SPDX JSON file is accepted. The commands below are suggestions, each writing
/// CycloneDX JSON:
/// - Trivy, with `--format cyclonedx`, which turns its vulnerability scanning off, so it
///   downloads no vulnerability database:
///   - a source tree, from its lock files and manifests:
///     `trivy fs --format cyclonedx --output sbom.cdx.json path/to/sources`;
///   - a binary, from the dependencies it embeds, such as a Rust binary built with
///     `cargo auditable build` (after `cargo install cargo-auditable`) or a Go binary:
///     `trivy rootfs --format cyclonedx --output sbom.cdx.json target/release/my-binary`
///     (`trivy fs` does not read binaries);
///   - a container image saved as an archive, such as by `docker save`, `podman save`, or
///     `buildah push` to `docker-archive:`:
///     `trivy image --input image.tar --format cyclonedx --output sbom.cdx.json`;
/// - Rust, from the Cargo metadata, after `cargo install cargo-cyclonedx`:
///   `cargo cyclonedx --format json` writes `{crate}.cdx.json` next to each `Cargo.toml` of the
///   workspace, `--override-filename sbom` naming it `sbom.json` instead;
/// - npm, once dependencies are installed (`npm ci`):
///   `npx @cyclonedx/cyclonedx-npm --output-file sbom.cdx.json`, or with npm itself,
///   `npm sbom --sbom-format cyclonedx > sbom.cdx.json` (through `sh -c` for the redirection);
/// - Python, after `pip install cyclonedx-bom`:
///   `cyclonedx-py requirements requirements.txt --output-file sbom.cdx.json` from a requirements
///   file, `cyclonedx-py environment path/to/venv/bin/python` for the packages installed in a
///   (virtual) environment, `cyclonedx-py poetry` and `cyclonedx-py pipenv` for those projects,
///   all taking `--output-file`.
///
/// For instance, with the volume `data` mounted at `/mnt/data` in a container `trivy` of the
/// runner, from a Trivy image:
/// ```mel
/// sbom: stepOn[runner=runner](
///     name="sbom",
///     executor_name=|wrap<string>("trivy"),
///     commands=[
///         |command("trivy", ["rootfs", "--format", "cyclonedx", "--output", "/mnt/data/build/my-binary.cdx.json", "/mnt/data/build/my-binary"])
///     ],
///     artifacts=[|evidence(|wrap<string>("data"), "build/my-binary.cdx.json", "my-binary-sbom", "sbom")]
/// )
/// ```
#[mel_function]
pub fn evidence(filesystem: Option<string>, path: string, name: string, kind: string) -> Artifact {
    Artifact {
        filesystem,
        path,
        name,
        file: true,
        evidence: Some(kind),
    }
}

/// Give the parts of an artifact.
///
/// `filesystem`, `path`, `name`, `file` and `evidence` are those of the artifact received
/// through `artifact`.
#[mel_treatment(
    input artifact Block<Artifact>
    output filesystem Block<Option<string>>
    output path Block<string>
    output name Block<string>
    output file Block<bool>
    output evidence Block<Option<string>>
)]
pub async fn unpack() {
    if let Ok(artifact) = artifact.recv_one_as::<std::sync::Arc<Artifact>>().await {
        let _ = filesystem
            .send_one(Value::Option(
                artifact
                    .filesystem
                    .clone()
                    .map(|filesystem| Box::new(Value::String(filesystem))),
            ))
            .await;
        let _ = path.send_one(artifact.path.clone().into()).await;
        let _ = name.send_one(artifact.name.clone().into()).await;
        let _ = file.send_one(artifact.file.into()).await;
        let _ = evidence
            .send_one(Value::Option(
                artifact
                    .evidence
                    .clone()
                    .map(|kind| Box::new(Value::String(kind))),
            ))
            .await;
    }
}
