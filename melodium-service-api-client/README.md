# Mélodium service API client crate

This crate is the HTTP client of the services around Mélodium, on the API of Cadence.CI (`api.melodium.tech`). It makes the calls of `melodium-api-client`, which it dereferences to, and the ones of the services: sign-in, accounts and organizations, runs, providers, storage, plans and consumption, inventory and vulnerabilities.

The client holds the addresses of the calls and the HTTP exchange. The types are the ones of `melodium-service-api-types`.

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
