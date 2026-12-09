
# Mélodium distribution crate

This crate provides Mélodium distribution protocol implementation.

## Security

Distribution connections use TLS 1.3 only, with the aws-lc-rs crypto provider, on both ends (`server_config` and `client_config`).

- **Key exchange**: the hybrid post-quantum X25519MLKEM768 group (ML-KEM-768, FIPS 203, combined with X25519) is negotiated first. A peer that does not offer it, such as an engine of version 0.11.1 or older, falls back to a classical group, so engines of both versions keep connecting to each other; the connection is post-quantum only when both ends are up to date.
- **Certificates**: chains are Ed25519, issued under the "Mélodium Distribution Root G2" of the `melodium-certs` crate. The embedded `localhost` chain and key are the same in every Mélodium binary, so they protect connections from other machines only. Moving certificate signatures to ML-DSA is tracked in [#182](https://gitlab.com/melodium/melodium/-/issues/182).

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.



