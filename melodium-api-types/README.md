# Mélodium API types crate

This crate provides the types the Mélodium engine sends to and receives from the API of Cadence.CI (`api.melodium.tech`): starting and following a run, reports, secrets, identity tokens, caches, uploads, artifacts and SBOM matching.

These types are a compatibility promise: engines already in the field talk to newer APIs. New fields are optional or have a default, enums of answers that may grow have an `Unknown` value, and nothing is removed.

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
