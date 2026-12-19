
# Changelog

## [v0.11.2] (2026-12-18)

- Setting modification times with write access on Windows, which needs it: `fs/archive::untar` on a rooted file system, such as a volume, failed on Windows with "Access is denied", directories never getting their times. Errors of `untar` name the entry they are about (#190).

## [v0.11.1] (2026-11-06)

- Adding `fs/archive::tar` and `fs/archive::untar`, archiving a directory of any file system into a tar stream and extracting one while the data flows, archives being deterministic (entries sorted, mode and modification time kept, owner 0), links kept as links and never followed, and extraction never writing out of its target, which it creates (#159).
- Adding `metadata`, `read_dir`, `read_link`, `create_link`, `set_metadata`, `remove` and `rename` to `FileSystemEngine`, breaking for its implementors, rooted file systems resolving every path within their root and never following links, and the `fs/file::remove`, `fs/file::rename` and `fs/dir::remove` treatments (#158).
- Adding `fs/dir::files`, the regular files of a tree as relative paths sorted by name, links never followed and left out with other entries (#158).
- Adding `rooted::RootedFileSystemEngine`, a file system rooted at a directory, whose paths are resolved within it with cap-std: `..`, absolute paths and links leading out of the directory are refused, even links created while it is used. `|local_filesystem` uses it when given a root, which it no longer joins paths to.

## [v0.11.0] (2026-10-15)

- Using async-fs and standard paths instead of async-std, which is discontinued; `write` flushes the file before `completed`, an error then giving `failed` (#104).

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

- Internal cleanup.

## [v0.9.1] (2025-10-23)

- No changes in this crate.

## [v0.9.0]

- Internal improvements.

## [v0.8.0]

- Updating content for new language elements.

## [v0.7.0]

- Adding exploration and metadata treatments and functions.

## [v0.6.0]

First release.
