# Mélodium API client crate

This crate is the HTTP client of the API of Cadence.CI (`api.melodium.tech`): the transport, with the token, the errors and what the API answered with them, and the calls the Mélodium engine makes (starting and following a run, reports, secrets, identity tokens, caches, uploads, artifacts and SBOM matching).

The client holds the addresses of the calls and the HTTP exchange. The types are the ones of `melodium-api-types`. Other clients, for the services around Mélodium, are built on its transport.

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
