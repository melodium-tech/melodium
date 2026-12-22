//! The source a run builds from, and who says so.

use serde::{Deserialize, Serialize};

/// The source a run builds from: a repository, a revision, a reference and a path in it, and who
/// says so (`origin`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Source {
    /// Where the repository is, as its clone URL or its project path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// The commit, or whatever identifies the content exactly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// The branch or tag the revision was taken from (`refs/heads/main`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// The program's path in the repository.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Who says so.
    #[serde(default)]
    pub origin: SourceOrigin,
}

/// Who says what the source of a run is, from the strongest answer to the weakest.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SourceOrigin {
    /// A verified trigger (a webhook, an API call, a schedule) the platform received.
    Trigger,
    /// The version of a job the platform hosts.
    JobVersion,
    /// The program itself, as declared in its run request: the only origin a request may claim.
    #[default]
    Program,
    /// An origin this version of the types does not know.
    #[serde(other)]
    Unknown,
}

impl std::fmt::Display for SourceOrigin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SourceOrigin::Trigger => "trigger",
            SourceOrigin::JobVersion => "job_version",
            SourceOrigin::Program => "program",
            SourceOrigin::Unknown => "unknown",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_defaults_to_the_program() {
        let source: Source =
            serde_json::from_str(r#"{"repository": "https://gitlab.com/a/b.git"}"#).unwrap();
        assert_eq!(source.origin, SourceOrigin::Program);
        let unknown: Source = serde_json::from_str(r#"{"origin": "satellite"}"#).unwrap();
        assert_eq!(unknown.origin, SourceOrigin::Unknown);
    }
}
