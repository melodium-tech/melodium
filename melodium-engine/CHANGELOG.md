
# Changelog

## Unreleased

- Adding `interruption::live_within`, living an engine for a given duration at most: it then ends as when interrupted, running tracks getting a grace period before being stopped. `interruption::last_ending` tells which of both happened (#213).
- Signals received once the engine has ended, while logs and reports are written out, exit the process 5 seconds later, as they do 5 seconds after the end of an engine they interrupted: they were ignored from then on. `interruption::FLUSH_TIMEOUT` is that time (#215).

## [v0.11.1] (2026-11-06)

- Masking the values secret sources give through `masked_values` from their registration (#154).
- Giving the tracks of inheriting sources the contexts of their parent track, their own replacing inherited ones of the same name, and checking them at genesis with the contexts available where the treatment hosting the source runs (#167).
- Keeping the types of generic sources in their entries, given to models when sources are invoked, and making tracks only for entries of the types asked (#166).
- Searching the revealed values in data leaving the engine, as is, in base64, URL-encoded, or as bytes when they are not text, never line by line as masking does (#162).
- Checking again the tracks of sources at genesis, suspended since 2025-02, each build being checked once whatever the number of paths leading to it, so that connection loops and missing contexts fail the genesis again, in a time proportional to the program (#170).
- Adding `Engine::add_secret_source`, giving a secret source before genesis, registered before the sources of models, so that a model registering the same scheme fails the launch (D0252), breaking for `Engine` implementors. Ending the engine shuts its secret sources down (#150).

## [v0.11.0] (2026-10-15)

- Moving from async-std, which is discontinued, to smol: tracks and continuous tasks run on threads owned by the engine (`runtime` module), one per core unless the `MELODIUM_THREADS` environment variable gives another number, and Unix signals are received through async-signal (#104).
- Running each track, and each continuous task of models, on the thread pool, so that tracks run in parallel; `Engine::stop` stops them, at the end of the grace period of interruptions or on a second one. No more tracks is told once every continuous task ended or waits for it too, as a running one can still create tracks (#147).
- Adding the `env:` and `file:` secret sources, the first one giving only the environment variables prefixed `MELODIUM_SECRET_`, behind the `environment` and `filesystem` features and never plainly revealing their secrets, the secret audit as debug events (and log lines for refusals and failures), and the masking of revealed values in logs (#134, #137).
- Adding `Engine::check_secrets` and `Engine::secrets_access`, breaking for `Engine` implementors (#134, #139).
- Registering the secret sources of models before any model is initialized, and checking at launch that secrets only this engine resolves have a source for their scheme; a scheme registered twice fails the launch (D0252), as does a secret located in a scheme without source (D0253). Secrets are only revealed once every model is initialized (#134).
- Ending runs gracefully on SIGINT, SIGTERM and SIGHUP, and as a best effort on the console control events of Windows, through `interruption::live_until_interrupted` (#131).
- Fixing models keeping their world alive through a reference cycle: models hold it weakly, and `world()` gives an owned `Arc` (#132).
- Wiping the masking registry once the last log is delivered, and before exit (#140).

## [v0.10.4] (2026-09-24)

- No changes in this crate.

## [v0.10.3] (2026-09-08)

- Adding byte-size watermark flow control to transmission `Output`, blocking the producer only once buffered data crosses a threshold instead of on every full receiver slot (overridable via `MELODIUM_TRANSMISSION_MAX_BUFFERED_BYTES`) (#112).
- Sharing one `Arc`-wrapped batch across fan-out receivers instead of deep-cloning it per receiver (#113).

## [v0.10.2] (2026-08-04)

- Implementing `World::wait_no_more_tracks`, fixing continuous tasks hanging forever when waiting on an event tied to a track that never runs.
- Waiting for log/debug transmission tasks to fully drain before `live()` returns, so listeners can rely on it as "everything has been delivered".

## [v0.10.1] (2026-05-29)

- No changes in this crate.

## [v0.10.0] (2026-03-02)

- Adding debug system with data dump capability (#102).
- Adding execution group ID and renaming job identifier to run ID.
- Migrating logging management to engine.
- Improving data transmission.
- Exposing running track count.

## [v0.9.2] (2026-01-15)

- Fixing I/O behavior for Block transmission.

## [v0.9.1]

- Improving track building mechanism.
- Adding stack size increase on need.

## [v0.9.0]

- Improving data transmission.
- Making engine able to manage different launch modes.

## [v0.8.0]

- Adding custom data types management.
- Adding generics management.
- Adding traits management.
- Source treatments can have `const` parameters.
- Including attributes.

## [v0.7.2]

- Fixing parameters const/var and contexts transmission.
- Checking empty data transmission between treatments.

## [v0.7.1]

- Improving shutdown mechanism.

## [v0.7.0]

- Improving design error reporting.
- Refactoring many design internal procedures.
- Makes collection updatable in designers.

## [v0.6.0]

First release.
