
# Changelog

## [v0.11.2] (2026-12-18)

- Using the aws-lc-rs crypto provider for TLS connections to databases, instead of ring, negotiating the hybrid post-quantum X25519MLKEM768 key exchange with servers offering it (#181).

## [v0.11.0] (2026-10-15)

- Moving to sqlx 0.9 with its smol runtime, instead of async-std, which is discontinued (#104).
- Adding the `password: Option<Secret<string>>` parameter to `SqlPool`, put into the connection URL when connecting (#136).
- Refusing query bindings holding secrets, previously bound as NULL (#136).

## [v0.10.4] (2026-09-24)

- No changes in this crate.

## [v0.10.3] (2026-09-08)

- Adapting to `melodium-common`'s new panic-free value casting and packed-array APIs (no behavior change).

## [v0.10.2] (2026-08-04)

- No changes in this crate.

## [v0.10.1] (2026-05-29)

- No changes in this crate.

## [v0.10.0] (2026-03-02)

- No changes in this crate.

## [v0.9.2] (2026-01-15)

- No changes in this crate.

## [v0.9.1] (2025-10-23)

- No changes in this crate.

## [v0.9.0]

- Moving Map data type.
- Fixing SQL behavior and engine closing.
- Applying treatment base nomenclature.

## [v0.8.0]

First release.

