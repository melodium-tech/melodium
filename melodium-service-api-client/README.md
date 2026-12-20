# Mélodium service API client crate

This crate is the HTTP client of the services around Mélodium, on the API of Cadence.CI (`api.melodium.tech`). It makes the calls of `melodium-api-client`, which it dereferences to, and the ones of the services: sign-in, accounts and organizations, runs, providers, storage, plans and consumption, inventory and vulnerabilities.

The client holds the addresses of the calls and the HTTP exchange. The types are the ones of `melodium-service-api-types`.

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
