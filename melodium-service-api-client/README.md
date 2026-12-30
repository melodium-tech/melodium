# Mélodium service API client crate

This crate is the HTTP client of the services around Mélodium, on the API of Cadence.CI (`api.melodium.tech`). It makes the calls of `melodium-api-client`, which it dereferences to, and the ones of the services: sign-in, accounts and organizations, runs, providers, storage, plans and consumption, inventory and vulnerabilities.

The client holds the addresses of the calls and the HTTP exchange. The types are the ones of `melodium-service-api-types`.

## Who may call what

Every method says who may call it, what it changes, and the failures a caller can act on; the errors themselves are described on `ApiError`.

- Calls that need a token take a user session token, as `auth_password`, `auth_mfa_login` and `register` give it, unless they say otherwise: a run token, the machine token of a run, a cluster token.
- Admins of an organization manage it: members, billing, policies, storage. Operators work in it: secrets, provider credentials, caches, artifacts. Lambda members start and read runs. Core staff, the members of the core organization, read what members read in any organization, and change nothing there unless a method says so.
- An organization that requires a second factor refuses its members who have none, as if they were not members (403). Sensitive changes need a recent check of the second factor (`auth_mfa_verify`), and answer 428 until then.
- Public methods need no token, and are limited per client address: 429 past the limit.

The methods are grouped by area: accounts and public pages, billing and consumption, compute (clusters, providers, spawn policies), runs and artifacts, storage (secrets, caches, storages of one's own), and the supply chain (inventory, vulnerabilities, VEX).

## JavaScript for browsers

With the `web` feature, the calls of the services are exported to JavaScript through `wasm-bindgen`, with the TypeScript definitions of the types. A crate defining the JavaScript class, which owns the final client, gets them in a few lines:

```rust,ignore
use melodium_service_api_client::{Api, HttpClient};

melodium_api_client::web_class!(WebApi, "Api", Api, |url| Api::new(HttpClient::new(), url));
melodium_service_api_client::web_exports!(WebApi, "Api");
```

`web_class!` defines the class with `new(url)`, `set_token(token)` and `unset_token()`, and `web_exports!` adds one method per `pub async fn` of the client, the ones of `melodium-api-client` included. A new method needs no other edit. The crate defining the class depends on `wasm-bindgen` and `wasm-bindgen-futures`, and builds for `wasm32-unknown-unknown`.

Check the build of the feature with:

```sh
cargo build --package melodium-service-api-client --features web --target wasm32-unknown-unknown
```

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
