# Changelog

## Unreleased

- `melodium dist` exits with the code 124 when it reaches `--duration` (#213).
- SIGTERM, SIGINT and SIGHUP end `melodium run` and `melodium dist` until they exit: once the engine had ended they were ignored, and only SIGKILL ended a process that hung (#215).

## [v0.11.2] (2026-12-18)

- Runs reporting to api.melodium.tech also report the usage of their machine on Linux, macOS and Windows: CPU, memory, disk (used space of the file system of the first volume, or else of the current directory) and network, sampled every 15 s and sent every minute, from the cgroup inside a Linux container and from the host elsewhere. `--api-report-disable-metrics` turns it off (#188).
- Runs reporting to api.melodium.tech always tell it their entrypoint and parameters, including those reporting only their status or taking no program dump, so that their consumption is attributed to their program (#189).
- Making aws-lc-rs the default crypto provider for TLS, instead of ring: distribution, HTTP, package, database, Kubernetes and Vault connections negotiate the hybrid post-quantum X25519MLKEM768 key exchange with peers offering it, such as up-to-date engines on distribution connections, and a classical group otherwise. Engines of both versions keep connecting to each other (#181).
- `melodium dist` keeps accepting connections until one sends a valid, accepted ask of distribution, or `--wait` runs out; refused attempts (wrong key, group or versions, failed or stalled TLS handshake, anything else sent) are logged with their address and reason and closed, and each pending connection has a short timeout for its handshake and first message, so a port scanner or a health check neither ends the worker nor delays the engine meant to connect. A `--wait` timeout with nobody connecting now exits with a non-zero code, as the launch failure it is (#171).
- `melodium dist` tells on its output and in its `--logs` file where it listens, the connection it accepted, the launch of the distribution, and the `--wait` timeout; a port already taken, or a certificate and key that cannot be used, is logged and exits with an error instead of panicking (#122).

## [v0.11.1] (2026-11-06)

- Adding the `api-run:token` secret source, giving the token of the api.melodium.tech run to the secret headers of requests to its endpoints, masked from the start; `api-run` is reserved as `api` is. The `distribution` feature brings `compression`, `crypto`, and the `http` and `json` packages, which `work` uses (#154).
- Adding the `api-id:<audience>` secret source, giving the identity token of the api.melodium.tech run for `audience`, such as `vault::Vault(auth="jwt", jwt="api-id:vault")`; `api-id` is reserved as `api` is (#153).
- Adding the `api:` secret source, in builds with the `distribution` feature: programs run by api.melodium.tech, with `melodium run` or `melodium dist`, read the secrets stored for their organization, such as `api:prod/db-password`, from the API with the token of their run (`MELODIUM_API_URL`, `MELODIUM_API_TOKEN`, `MELODIUM_RUN_ID`). Elsewhere these secrets are refused with the reason, and `api` is reserved: a model registering it fails the launch (D0252). `secret_sources` gives the sources given to engines (#150).

## [v0.11.0] (2026-10-15)

- Moving from async-std, which is discontinued, to smol; the number of threads running tracks is given by `MELODIUM_THREADS`, one per core by default, and `api_report` gives a `smol::Task`, breaking for library users (#104).
- Running tracks in parallel, on one thread per core by default (#147).
- Requiring Rust 1.94, as the dependencies of the editions do (#136).
- Adding secret parameters, given as locators on the command line, and `--check-secrets` to resolve them before running (#134).
- Adding the `environment` feature, giving programs the environment variables prefixed `MELODIUM_SECRET_` as `env:` secrets, and the `file:` secret source to the `fs` feature; the standard and desktop editions have both, the WebAssembly and mock ones neither (#134).
- Ending runs gracefully on SIGINT, SIGTERM and SIGHUP, exiting with code 128 plus the signal number, and as a best effort on Windows on Ctrl+C, Ctrl+Break, console close, logoff and shutdown, exiting with `STATUS_CONTROL_C_EXIT`; a failed launch now exits with code 1 (#131, #134).
- Wiping plaintext held from secrets before exiting, including on handled signals (#140).
- Taking `melodium dist` keys from `--recv-key-file`/`--send-key-file` or the `MELODIUM_DIST_RECV_KEY`/`MELODIUM_DIST_SEND_KEY` environment variables; `--recv-key`/`--send-key` still work with a warning, as other local users can read process arguments (#130).
- Breaking: `melodium dist` refuses plain TCP (`--disable-tls`) on addresses other than loopback ones unless `--allow-plain-tcp` is given, and warns about plain TCP otherwise (#130).
- Taking the API token of the `cicd` template of `melodium new` as a secret, and fixing its `advanced` entrypoint (#136).
- Adding the `vault` and `crypto` packages, the latter signing and verifying data with HMAC and checking received tokens against secrets, such as for webhooks (#138, #136).

## [v0.10.4] (2026-09-24)

- No longer defaulting execution debug level to `Detailed`, which cloned every transmitted payload into debug events and could grow memory without bound on byte-heavy streams; now defaults to `Basic` when something will consume debug events (`--debug` path given, or `--api-report` enabled) and `None` otherwise, overridable with the new `--debug-level` option.
- Bounding the internal log/debug channels feeding `--api-report` as a last-resort safety net (overridable via `MELODIUM_REPORT_CHANNEL_CAPACITY`), now that `report_logs`/`report_debug` always drain promptly regardless of how the reporting endpoint behaves.

## [v0.10.3] (2026-09-08)

- Making the distribution protocol more robust under load: capped wire frames, bounded log/debug channels, and a fix for a race that could silently drop the tail of a stream when a port closed while a same-port write was still in flight.
- Adding a packed representation for homogeneous scalar arrays, reducing the memory footprint of large byte/numeric buffers.
- Making value casting panic-free throughout the standard library instead of risking a panic on a type mismatch.
- Reorganizing usage examples into `tutorial/` and `showcase/` directories with a top-level index.
- Fixing the docs.rs build.
- Building Linux release binaries against an older glibc baseline (Debian bullseye) for broader distribution compatibility.

## [v0.10.2] (2026-08-04)

- Fixing several hangs/deadlocks in distributed execution: idle connections being torn down under load, `stop`/`continuous` blocking forever when a worker is never dispatched, and CI/CD steps hanging the engine when a runner fails to set up.
- Flushing live log and debug files on every line/event instead of only at the end of the run.
- Documenting Standard, Desktop, Container, and WebAssembly editions in the README.

## [v0.10.1] (2026-05-29)

- Adding program details to execution reporting (#106).
- Improving installation script.
- Adding `audio-mel`, `ml-mel`, and `record-mel` packages.
- Adding usage examples.

## [v0.10.0] (2026-03-02)

- Adding debug/dump execution mode (#102).
- Softening CLI argument parsing for parameters (#100).
- Adding WebAssembly library compilation target (#104).
- Adding execution reporting with run IDs and execution group IDs.
- Migrating to new logging system.

## [v0.9.2] (2026-01-15)

- No changes in this crate.

## [v0.9.0]

- Adding `check` command.
- Adding `dist` command.
- Adding `new` command.
- Providing distribution across engines.
- All changes included in v0.9.0 crates.

## [v0.8.0]

- Adding direct entrypoint call through CLI.
- Adding custom data types management.
- Adding generics management.
- Adding traits management.
- Source treatments can have parameters.
- Including language attributes.
- Uniting disparate core libes into `std`.

## [v0.7.1]

- Adding `.jeu` files management as usual packages.
- Fixing code restitution issues.

## [v0.7.0]

- Improving user error reporting.
- Refactoring loading process.
- Adding packages management.
- Adding `.jeu` format management.
- Easing portability.
- Allow selective documentation.

## [v0.6.1]

- Making loading function use LoadingConfig.
- Exposing core built-in elements.

## [v0.6.0]

- Complete refactoring and division between multiple Rust crates within project workspace

## [v0.5.3] (2022-11-03)

### Bugs fixes

- Documentation CLI ignores root option #49
- Documentation subareas wrongly listed #53
- Drawing tells errors #48
- Disabling non-connecting connection #26
- Self-to-Self connections are refused #50

## [v0.5.2] (2022-11-01)

### Features

- Embedded documentation in descriptors
- Core elements embedded documentation #24
- Core functions documentation #22
- Descriptors printables idiomatically #46

### Changed

- Documentation generation using engine
- Roots management updated

## [v0.5.1] (2022-10-04)

### Bug fixes

- Models parameters assignation
- Standard library visibility for external crates
- Standard library arithmetic area fixes

### Changed

- Standard library documentation

## [v0.5.0] (2022-09-28)

### Features

- Embedding standard library
- Managing `jeu` file format
- Graph generation as SVG
- Internal designer allowing elements removal
- Scripts restitution from designers

### Changed

- New CLI
- Cleaning up obsolete 'empty' connections code

## [v0.4.0] (2022-07-28)

### Bug fixes

- Implemented core components missing in core collection
- Engine behavior with stdio fixed #45
- Builds step stop erasing some futures

### Features

- Supporting `0xFF` syntax for bytes #21
- Supporting `'§'` syntax for chars #21
- Implementing binary operations for `bool` and `byte` #32
- Conversion between `f32` and `f64` types #33
- Trigonometric operations for `f32` and `f64` #34
- Comparison operators for all numeric types #36
- Adding min/max selectors for all numeric types #35
- `StreamBlock` & `StreamVecBlock` able to stream any data type #37
- `StaticVecFill` & `StaticVecBlockFill` available #37
- `Emit`ters available for all types
- Adding filters for all types #40
- Adding counters, sizers, and fitters for all types #41
- Adding conversion from `byte` to any data kind #43
- Adding merge of streams of same types & structures #44
- Generic files reader & writer #27

### Changed

- Standard library reorganized
- Doc generation allowing Mermaid.js graphs
- `BlockStream` renamed `BlockAllStream` to match behavior #37
- `StreamBlock` behavior rectified for scalar values #37
- Data generation made through new standard library sequences #37
- Unused core elements removed #37
- When sigterm is not handled by script it asks for engine end
- Conversion to `byte` now gives vectors #42

## [v0.3.0] (2022-06-10)

### Bug fixes

- Unused outputs are valid
- Fixing Windows compilation (signals removed)

### Features

- Supporting functions calls #11
- Adding arithmetic function #15
- Adding arithmetic treatments #15
- Stdin and Stdout are now reachable #18
- Process signals can be handled #19
- `void` datatype added #25
- Universal scalar conversion to `void` #28
- Stream triggers for all types #28
- Static filling for all scalar types from `void` #29
- Universal vector conversion to `void` #31
- Linearizers and organizers available for all types #30
- Static filling for all vector types from `void` pattern #29

### Changed

- Treatments got internal buffers for processing inputs #23

## [v0.2.1] (2022-05-09)

### Bug fixes
- Avoiding panic on absent parameter having default value

### Features
- Extending standard library
- Proposing documentation generator #5
- Providing text encoding and decoding #12

## [v0.2.0] (2022-04-25)

### Bug fixes
- Cleaning all warnings present in code

### Features
- Providing a standard library
- Adding host system sound connection
- Adding Wave audio format decoding and encoding
- Providing multiple text formats decoding
- Improving errors reporting and diagnostic #2
- Making tracks checks, reporting infinite loop and missing input #8
- Adding new syntax for `const`/`var` parameters #9

### Changed
- Improving transmission implementation between treatments #4
- Improving tracks scheduling and execution #10
- Providing generic model structure #7
- Providing generic treatment structure #4
- Refactoring core implementations #3 #4 #6 #7
- Using Rust 1.60 as minimal version #3
- Keeping tracks inheritance informations #10
