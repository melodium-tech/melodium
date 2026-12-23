# Mélodium service API types crate

This crate provides the types of the services around Mélodium, as the API of Cadence.CI (`api.melodium.tech`) gives them: sign-in, accounts and organizations, runs, providers, storage, plans and consumption, inventory and vulnerabilities. They are the types the console, the MCP, the VS Code extension, Compositeur and the public pages rely on.

They are a compatibility promise: new fields are optional or have a default, enums of answers that may grow have an `Unknown` value, and nothing is removed. The types of what the engine exchanges with the API are the ones of `melodium-api-types`, which this crate re-exports.

## Reading the types

Amounts are `Money`: a decimal number of units of a currency, never cents unless a field says `_cents`. Prices are never converted between currencies: totals come one per currency. Countries are ISO 3166-1 alpha-2 codes, languages ISO 639-1, currencies ISO 4217, time zones IANA names. Dates, ids and the units of what runs ask for are as in `melodium-api-types`.

Look at the [Mélodium Project](https://melodium.tech/) for more detailed information.
