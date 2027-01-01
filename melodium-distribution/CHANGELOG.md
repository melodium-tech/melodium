
# Changelog

## Unreleased

- `melodium dist --duration` stops the steps still running 10 seconds after the maximum duration: it waited for them without limit. The limit is logged as an error, the engine that asked for the distribution is told which reason stopped its tracks, and the process exits with the code 124 (#213).

## [v0.11.2] (2026-12-18)

- Negotiating the hybrid post-quantum X25519MLKEM768 key exchange (ML-KEM-768 with X25519) on distribution connections, through the aws-lc-rs crypto provider instead of ring, a peer not offering it falling back to a classical group. `server_config`, `client_config` and `crypto_provider` give the TLS settings both ends share (#181).
- `melodium dist` keeps accepting connections until one sends a valid, accepted ask of distribution, or `--wait` runs out: a connection failing its TLS handshake, sending anything else, or being refused (wrong key, group or versions) is answered, logged with its address and the reason, and closed, the listener going on waiting. Each pending connection gets a short timeout (`MELODIUM_DIST_HANDSHAKE_TIMEOUT_SECS`, 10 seconds by default) for its handshake and first message, and handshakes run concurrently, so a slow or silent client never holds the listener. Refused attempts are not launch failures: only the `--wait` timeout is reported to the API, and `melodium dist` then exits with a non-zero code saying no distribution was launched (#171).
- The listener logs where it listens (the address actually bound, so a port chosen by the system is told), with or without TLS and for how long it waits, the connection it accepted and the run asking, the launch of the distribution or why it failed, and the `--wait` timeout. An address that cannot be listened on, or a TLS certificate and key that cannot be used, is logged and fails the launch instead of panicking (#122).

## [v0.11.1] (2026-11-06)

- Breaking: `launch_listen`, `launch_listen_localcert` and `launch_listen_unsecure` take the secret sources given to the engine, such as `api` on api.melodium.tech workers (#150).

## [v0.11.0] (2026-10-15)

- Moving from async-std, which is discontinued, to smol (#104).
- Sending secrets to distant engines following their transmission policy, values only over TLS (#139).
- Failing the launch, instead of panicking, when a parameter cannot be received (#139).
- Ending distributed runs gracefully on interruption (#131).
- Renewing the embedded certificate chain, issued by the "Mélodium Distribution CA G2" intermediate under the G2 root, valid until 2031 (#128).
- Testing that the embedded certificates do not expire within 180 days (#128).

## [v0.10.4] (2026-09-24)

- Adding a `debug_level: Option<DebugLevel>` parameter to `launch_listen`, `launch_listen_localcert`, and `launch_listen_unsecure`, so callers can pick the debug event detail level instead of always running at `Detailed`, which cloned every transmitted payload into debug events. Defaults to `Basic` when debug senders are given and `None` otherwise.

## [v0.10.3] (2026-09-08)

- Adding chunked, size-capped wire framing: a hard ceiling on a single frame (previously trusting a peer's claimed length up to ~4 GiB) and a soft target for splitting large batches, both overridable (`MELODIUM_DIST_PROTOCOL_MAX_FRAME_BYTES`, `MELODIUM_DIST_PROTOCOL_MAX_BATCH_CHUNK_BYTES`) (#114).
- Bounding log/debug event channels and capping in-flight concurrent message handling per connection, so a fast peer or a slow local consumer now applies back-pressure instead of growing memory without limit (`MELODIUM_DIST_LOG_CHANNEL_CAPACITY`, `MELODIUM_DIST_DEBUG_CHANNEL_CAPACITY`, `MELODIUM_DIST_MAX_CONCURRENT_MESSAGES`) (#115).
- Fixing a race where a `CloseInput`/`CloseOutput` message could be handled before a same-port data write still in flight, silently dropping the tail of a stream.

## [v0.10.2] (2026-08-04)

- Fixing protocol idle timeout being too close to the keepalive probe interval, causing healthy connections to be torn down under load.
- Adding a teardown grace period safety net (overridable via `MELODIUM_DIST_TEARDOWN_TIMEOUT_SECS`) so a stuck connection/log/debug teardown cannot hang a run forever.
- Making `launch_listen`, `launch_listen_localcert`, and `launch_listen_unsecure` report whether the run actually launched.

## [v0.10.1] (2026-05-29)

- No changes in this crate.

## [v0.10.0] (2026-03-02)

- Adding debug data transmission.
- Adding launch and end signals.
- Updating raw data transmission.
- Updating distribution protocol.
- Enabling execution reporting.

## [v0.9.0]

First release.
