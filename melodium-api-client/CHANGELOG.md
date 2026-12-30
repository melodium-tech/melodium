
# Changelog

## Unreleased

- New crate, with the transport to the API of Cadence.CI and the calls the engine makes (#192).
- `Api::execution_run_access` gives nothing while the machine of a run is not ready, the API answering `202`, instead of failing to read an empty answer (#193).
- JavaScript face for browsers with the `web` feature: `web_exports!` and `web_class!`, generated from the client code by `melodium-api-web-macro`, with `ApiError` and `ApiErrorKind` (#200).
- Every method is documented: what it does, the token it takes, what it changes and the failures a caller can act on, and so are the errors and the transport (#207).
- `#![deny(missing_docs)]`: a public item without a doc comment fails the build (#207).
- `tests/doc_comments.rs` fails on a method whose doc comment does not start with one sentence on its own line (#207).
