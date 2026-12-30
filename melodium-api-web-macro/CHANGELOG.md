
# Changelog

## Unreleased

- New crate, with `#[web_api]`, exporting the `pub async fn` of an `impl` of the HTTP clients to JavaScript (#200).
- Methods returning `ApiResult<Uuid>`, `ApiResult<Option<Uuid>>` or `ApiResult<Vec<Uuid>>` compile, the converter is given inline to `map` so its argument is typed by the call (#200).
- The wrappers carry the doc comments of their methods, so that they reach the `.d.ts` (#207).
