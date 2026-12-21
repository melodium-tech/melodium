
# Changelog

## Unreleased

- New crate, with the transport to the API of Cadence.CI and the calls the engine makes (#192).
- `Api::execution_run_access` gives nothing while the machine of a run is not ready, the API answering `202`, instead of failing to read an empty answer (#193).
- JavaScript face for browsers with the `web` feature: `web_exports!` and `web_class!`, generated from the client code by `melodium-api-web-macro`, with `ApiError` and `ApiErrorKind` (#200).
