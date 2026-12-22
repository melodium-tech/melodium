
# Changelog

## Unreleased

- New crate, with the types the engine exchanges with the API of Cadence.CI (#191), the manifest of an artifact included.
- Adding `Arch::host`, the architecture of the machine a build runs on, and `Display` for `Gpu`, as the engine needs them (#193).
- Adding the tests of the artifact types that were left behind (#194).
- Every public type, field and variant is documented: what it means, its units and formats, and what an absent value means (#207).
- `#![deny(missing_docs)]`: a public item without a doc comment fails the build (#207).
