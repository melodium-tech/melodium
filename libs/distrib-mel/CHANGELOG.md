
# Changelog

## Unreleased

- `distribute` emits `failed` and `error` when its track is stopped by the distant engine, interrupted or at the end of its maximum duration, and keeps them open until the track ends for that: the track looked like having finished (#213).
- A lost connection with a distant engine is logged as an error, with its cause and the `label` given to the distant engine. `distribute` emits `failed` and `error` for the tracks that were running, and gives this reason instead of `Distribution failed` for those asked for afterwards (#217).

## [v0.11.2] (2026-12-18)

- Connecting with the TLS settings of `melodium-distribution`, negotiating the hybrid post-quantum X25519MLKEM768 key exchange with up-to-date engines, and a classical group with older ones (#181).

## [v0.11.0] (2026-10-15)

- Moving from async-std, which is discontinued, to smol (#104).
- Sending secrets in launch parameters and `send*` data following their transmission policy, values only over TLS (#139).
- Revealing the keys of the access only to authenticate the connection in `start`, which fails on malformed keys (#136).
- Breaking: refusing plain TCP to addresses other than loopback ones unless the access allows it, and warning about plain TCP otherwise (#130).
- Fixing the last logs and debug events of the distant engine being lost: a distribution ends once its debug events ended too, and the messages already received are handled when the connection is lost (#147).

## [v0.10.4] (2026-09-24)

- No changes in this crate.

## [v0.10.3] (2026-09-08)

- Adopting the new chunked, size-capped wire framing and bounded channel limits from `melodium-distribution` (#114, #115).
- Fixing the client-side twin of the `CloseOutput`-before-pending-write race, mirroring the server-side fix in `melodium-distribution`.

## [v0.10.2] (2026-08-04)

- Fixing `DistributionEngine::stop`/`continuous` hanging forever when `start` is never called (e.g. worker dispatch failing upstream).
- Retrying keepalive `Probe` up to 3 times before treating a connection as dead, instead of failing it on a single transient send error.

## [v0.10.1] (2026-05-29)

- No changes in this crate.

## [v0.10.0] (2026-03-02)

- Adding debug data transmission.
- Exposing running IDs.

## [v0.9.1]

- Improving track distribution synchronisation mechanism.

## [v0.9.0]

First release.

