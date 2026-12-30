# Mélodium API types crate

This crate provides the types the Mélodium engine sends to and receives from the API of Cadence.CI (`api.melodium.tech`): starting and following a run, reports, secrets, identity tokens, caches, uploads, artifacts and SBOM matching.

These types are a compatibility promise: engines already in the field talk to newer APIs. New fields are optional or have a default, enums of answers that may grow have an `Unknown` value, and nothing is removed.

## Reading the types

Dates are `DateTime`, in UTC, written as RFC 3339. Ids are UUIDs. What a run asks for is in millicores for CPU (`1000` is one CPU), megabytes for memory and storage, and seconds for durations. A field said to be absent is `null` or left out of the JSON. Every type and field says what it means and where it appears; an `Unknown` value is one the version of the types reading it does not know.

With the `typescript` feature, the types have their TypeScript definitions, with their doc comments as JSDoc. The comments of enum variants do not reach those definitions.

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
