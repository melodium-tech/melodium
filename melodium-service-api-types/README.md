# Mélodium service API types crate

This crate provides the types of the services around Mélodium, as the API of Cadence.CI (`api.melodium.tech`) gives them: sign-in, accounts and organizations, runs, providers, storage, plans and consumption, inventory and vulnerabilities. They are the types the console, the MCP, the VS Code extension, Compositeur and the public pages rely on.

They are a compatibility promise: new fields are optional or have a default, enums of answers that may grow have an `Unknown` value, and nothing is removed. The types of what the engine exchanges with the API are the ones of `melodium-api-types`, which this crate re-exports.

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
