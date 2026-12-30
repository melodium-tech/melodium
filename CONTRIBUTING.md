# Contributing to Mélodium

Thank you for your interest in contributing to **Mélodium**! We welcome contributions from everyone, whether you're fixing bugs, improving documentation, or adding new features.

---

## Code of Conduct

By participating in this project, you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md). Please read it to understand the expectations for all contributors.

---

## How to Contribute

### 1. Reporting Bugs
If you encounter a bug, check the [work items](https://gitlab.com/melodium/melodium/-/work_items) to see if it has already been reported. If not, open a new issue using the provided template. Include:
- A clear description of the bug.
- Steps to reproduce it.
- Your environment (OS, Rust version, Mélodium version, etc.).

### 2. Suggesting Features
To propose a new feature, open an issue using the "Feature Request" template. Describe:
- The feature and its use case.
- Why it would be beneficial to the project.

### 3. Contributing Code
To contribute code:
1. **Fork** the repository on GitLab.
2. Clone your fork locally:
   ```bash
   git clone https://gitlab.com/[your-username]/[project].git
   ```
3. Create a new branch for your changes:
   ```bash
   git checkout -b [your-branch-name]
   ```
4. Make your changes and test them thoroughly.
5. Commit your changes with a descriptive message:
   ```bash
   git commit -m "Add [feature] or Fix [bug]"
   ```
6. Push your changes to your fork:
   ```bash
   git push origin [your-branch-name]
   ```
7. Open a **Merge Request (MR)** from your fork to the main repository. Use the MR template to describe your changes.

---

## Coding Standards

- Follow the project's coding style (e.g., idiomatic Rust with `cargo fmt` and Mélodium conventions).
- Ensure your code is well-documented.
- Write tests for your changes and ensure all tests pass before submitting an MR.

---

## Documenting the API crates

The doc comments of `melodium-api-types`, `melodium-service-api-types`, `melodium-api-client` and `melodium-service-api-client` are their only documentation: rustdoc on docs.rs, the TypeScript definitions of the `typescript` and `web` features, the description of each client method as a tool of the API, and docs.cadence.ci all read them. The same rules apply to every client and types crate built on them.

**Client methods.** In this order, each part only when it applies:
- First line: one sentence, in the active voice, from the caller's side, ending with a period and followed by a blank `///` line. It must stand alone as a tool description: no type or method name repeated, no "Returns" by habit.
- Who may call it: the role (Admin, Operators, any member, core staff) or the token (user session, run token, machine token, cluster token, public), as the server checks it.
- What it changes: costs money, sends an email, cannot be undone, starts something that goes on after the call. A method that only reads says nothing about it.
- What arguments and the result mean when their types do not say it: units, which id, what `None` or an empty list means, order and paging.
- Failures a caller can act on, with the HTTP status in parentheses: not found, refused, quota, conflict. No "returns an error on failure".
- The method to call before or after, when the flow is not obvious, as ``[`Api::method`]``.

**Types.** The type says what the thing is and where it appears. Every field and variant gets a line: units (bytes, millicores, seconds, cents), formats (RFC 3339, ISO codes, purl), what an absent `Option` means, which states are final. Say what serde fixes only when it surprises.

**Modules and crates.** Each module starts with a `//!` paragraph naming the area it covers. A concept is explained once, where it lives (roles and tokens in the client README, errors on `ApiError`), and named elsewhere.

**Style.** Plain English, one to three sentences for most items, no em dash, no marketing words. Describe the contract, never how the server is built (storage, providers' internals, secret handling), and never link to private documents. Every statement is checked against the server; a fact that cannot be established is left out and reported. Comments must read well as JSDoc: name things in backticks (``[`Api::method`]`` reads as code in both), no code blocks in method comments. Comments of enum variants do not reach the TypeScript definitions.

**Checks.** `#![deny(missing_docs)]` fails the build on an undocumented public item; `tests/doc_comments.rs` of each client fails on a method whose first line is not one sentence; the `doc:api:check` job runs `cargo doc` with `RUSTDOCFLAGS="-D warnings"`, with and without the `typescript` and `web` features.

---

## Testing

Ensure all CI tests pass before submitting an MR.

---

## Documentation

Documentation is crucial! If you add or modify functionality, update the relevant documentation.

---

## Communication

- Join our discussion channel on [Matrix](https://matrix.to/#/#melodium:matrix.org) to ask questions or discuss contributions.
- Exchange on [BlueSky](https://bsky.app/profile/melodium.tech) and [Mastodon](https://mastodon.social/@melodium).
- Be respectful and constructive in all interactions.

---

## License

By contributing to this project, you agree that your contributions will be licensed under the project's EUPL license.

---

## Acknowledgments

Thank you to all contributors who help make this project better! 🎉