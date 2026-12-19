
# Changelog

## [v0.11.2] (2026-12-18)

- Reading the outputs of spawned commands until their end: once the process exited, what was still in its pipes could be lost.
- Discarding what spawned commands write on outputs left unconnected, instead of closing their pipes: the next write of the process failed, killing it with SIGPIPE on Unix (#186).
- Documenting how commands run on Windows, `.bat` and `.cmd` scripts needing `cmd /c` and PowerShell ones `powershell -File` (#172).

## [v0.11.0] (2026-10-15)

- Running commands with async-process instead of async-std, which is discontinued (#104).
- Adding secret environment variables (`|with_secret_variables`) and a secret standard input (`|with_secret_stdin`) to `Environment`, also for secrets received at runtime (`process/environment/block`), revealed by the treatment running commands and never put in command arguments (#136).
- Breaking: `ExecutorEngine` methods take the revealed secrets (#136).

## [v0.10.4] (2026-09-24)

- No changes in this crate.

## [v0.10.3] (2026-09-08)

- Adapting to `melodium-common`'s new panic-free value casting and packed-array APIs (no behavior change).

## [v0.10.2] (2026-08-04)

- No changes in this crate.

## [v0.10.1] (2026-05-29)

- No changes in this crate.

## [v0.10.0] (2026-03-02)

- No changes in this crate.

## [v0.9.2] (2026-01-15)

- No changes in this crate.

## [v0.9.1]

- Adding terminable exec and spawns.

## [v0.9.0]

- Managing processes from multiple kinds.
- Creating Environment data type.
- Creating Command data type.

## [v0.8.0]

First release.