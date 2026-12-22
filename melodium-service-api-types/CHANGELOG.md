
# Changelog

## Unreleased

- New crate, with the types and calls of sign-in, accounts, organizations and public pages (#194).
- Adding runs, groups, reports and artifacts: run tokens, listings and searches, logs, debug events and program dumps, artifacts and their events, and render grants (#195).
- Adding providers, spawn policies, image aliases and clusters: provider keys, zones, instances and resources, the audit of calls made on provider accounts, spawn policy versions with their tests, replays and decisions, image aliases, and the clusters a user manages with their tokens (#196).
- Adding secrets, storage backends, caches and artifact tokens: secrets and their rules and accesses (values are written, never read back), the storage backends of an organization with their checks, caches and their scopes, and artifact tokens (#197).
- Adding plans, billing, limits and consumption: plan suggestions and subscriptions, coupons, the limits of an organization, what runs, groups, programs and organizations consumed and cost, usage metrics, comparisons of programs, recommendations, and the charges of the Clever Cloud add-on (#198).
- Adding inventory, vulnerabilities and VEX: the inventory of a run and its export and search, the findings of an SBOM, the vulnerability policy of an organization, VEX statements and their export, and compliance flags with their incidents (#199).
- Every public type, field and variant is documented: what it means, its units and formats, and what an absent value means (#207).
- `#![deny(missing_docs)]`: a public item without a doc comment fails the build (#207).
