use crate::api;
use melodium_core::{executive::*, *};
use melodium_macro::{mel_data, mel_function};

/// The source a run builds from, as the program declares it.
///
/// It is the repository, the revision, the reference and the path in the repository of what the
/// program checked out, which only the program knows. Given to `setupRunner` or `distant`, it is
/// sent with the request of the worker, and api.melodium.tech records it on the run of the worker
/// and the runs it starts.
///
/// In the provenance api.melodium.tech signs for a run, this source is the claim of the program,
/// with the `program` origin: the program could declare anything. Runs launched by jobs will get
/// their source from their trigger instead, recorded by the platform.
///
/// `ToString` and `Display` return the repository, the reference and the revision given, such as
/// `"https://gitlab.com/group/project.git refs/heads/main 1f316f6c"`.
#[mel_data(
    traits (PartialEquality Serialize Deserialize Display ToString)
)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source(pub api::Source);

impl ToString for Source {
    fn to_string(&self) -> String {
        [
            &self.0.repository,
            &self.0.reference,
            &self.0.revision,
            &self.0.path,
        ]
        .into_iter()
        .flatten()
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
    }
}

impl Display for Source {
    fn display(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
        write!(f, "{}", ToString::to_string(self))
    }
}

/// Return the source a run builds from, as the program declares it.
///
/// - `repository`: where the repository is, as its clone URL or its project path, such as
///   `https://gitlab.com/group/project.git`;
/// - `revision`: the commit, or whatever identifies the content exactly;
/// - `reference`: the branch or tag the revision was taken from, such as `refs/heads/main`;
/// - `path`: the path of the program in the repository, if any.
///
/// An empty string is a part not given, so programs can pass what their own arguments received,
/// such as `|source(repository, commit, "", "")` with `--commit "$CI_COMMIT_SHA"`.
#[mel_function]
pub fn source(repository: string, revision: string, reference: string, path: string) -> Source {
    declared(repository, revision, reference, path)
}

/// The source the program declares, empty parts left out.
fn declared(repository: String, revision: String, reference: String, path: String) -> Source {
    let given = |part: String| Some(part).filter(|part| !part.is_empty());
    Source(api::Source {
        repository: given(repository),
        revision: given(revision),
        reference: given(reference),
        path: given(path),
        origin: api::SourceOrigin::Program,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_parts_are_not_given() {
        let declared = declared(
            "https://gitlab.com/group/project.git".to_string(),
            "1f316f6c".to_string(),
            String::new(),
            String::new(),
        );
        assert_eq!(declared.0.reference, None);
        assert_eq!(declared.0.path, None);
        assert_eq!(declared.0.origin, api::SourceOrigin::Program);
        assert_eq!(
            ToString::to_string(&declared),
            "https://gitlab.com/group/project.git 1f316f6c"
        );
    }
}
