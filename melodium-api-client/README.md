# Mélodium API client crate

This crate is the HTTP client of the API of Cadence.CI (`api.melodium.tech`): the transport, with the token, the errors and what the API answered with them, and the calls the Mélodium engine makes (starting and following a run, reports, secrets, identity tokens, caches, uploads, artifacts and SBOM matching).

The client holds the addresses of the calls and the HTTP exchange. The types are the ones of `melodium-api-types`. Other clients, for the services around Mélodium, are built on its transport.

## Calls and errors

Every method says which token it takes, what it changes, and the failures a caller can act on: most calls of the engine take a run token, or the machine token of the run they are about. The errors are described on `ApiError`.

## JavaScript for browsers

With the `web` feature, the calls the engine makes are exported to JavaScript through `wasm-bindgen`, with the TypeScript definitions of the types. A crate defining the JavaScript class, which owns the final client, gets them in a few lines:

```rust,ignore
use melodium_api_client::{Api, HttpClient};

melodium_api_client::web_class!(WebApi, "Api", Api, |url| Api::new(HttpClient::new(), url));
melodium_api_client::web_exports!(WebApi, "Api");
```

`web_class!` defines the class with `new(url)`, `set_token(token)` and `unset_token()`, and `web_exports!` adds one method per `pub async fn` of the client. A new method needs no other edit. The crate defining the class depends on `wasm-bindgen` and `wasm-bindgen-futures`, and builds for `wasm32-unknown-unknown`.

Check the build of the feature with:

```sh
cargo build --package melodium-api-client --features web --target wasm32-unknown-unknown
```

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
