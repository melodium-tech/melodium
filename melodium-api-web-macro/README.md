# Mélodium API web macro crate

This crate holds `#[web_api(export = "<name>")]`, the attribute macro that exports the `pub async fn (&self, ..) -> ApiResult<T>` of an `impl` block of the HTTP clients of the API of Cadence.CI (`melodium-api-client`, `melodium-service-api-client`) to JavaScript, through `wasm-bindgen`.

The `impl` block is kept as it is. With the `web` feature of the client crate, the macro also defines a hidden `macro_rules!` that a crate defining the JavaScript class invokes to get the wrappers of the methods, with the same names, errors mapped to `ApiError`, `Uuid` given as strings, and the doc comments of the methods, which reach the TypeScript definitions. A signature the macro cannot map, or a public `async` method that does not take `&self`, is a compile error naming the method.

It is meant to be used by the clients only, which document how to export their methods.

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
