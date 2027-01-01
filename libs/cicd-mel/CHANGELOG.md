
# Changelog

## Unreleased

- Steps stopped with their worker, interrupted or at the end of its `max_duration`, emit `failed` and log the reason: they only emitted `finished` (#213).
- A step whose worker is lost (killed, out of memory, network cut) emits `failed` and logs the reason. It ended without a word, the next step being the one reported as failed (#217).

## [v0.11.2] (2026-12-18)

- Adding `cicd/steps::checkVulnerabilities`, a step checking on a runner the vulnerabilities api.melodium.tech finds in an SBOM, failing on the severity given by `fail_on` (`cicd/vulnerability::|critical`, `|high`, `|medium`, `|low`), with `on_unavailable` (`|fail` or `|warn`). `cicd/steps::step` takes a `gate` input, and gives `vulnerable`, `gate_passed` and `gate_failed` (#184).
- Documenting with `cicd/artifact::|evidence` how programs make SBOMs as commands of ordinary steps and push them as `sbom` evidence, the SBOM being the claim of the program that api.melodium.tech matches against known vulnerabilities: Trivy with `--format cyclonedx`, which needs no vulnerability database (`fs` for sources, `rootfs` for binaries built with `cargo auditable`, `image --input` for image archives), `cargo cyclonedx`, `@cyclonedx/cyclonedx-npm` or `npm sbom`, and `cyclonedx-py`; any CycloneDX or SPDX JSON is accepted (#177).
- Running scripts of GitHub Actions steps without `shell` with Windows PowerShell (`powershell`) on Windows when `pwsh` isn't in `PATH`, as on Windows Server, and giving the scripts Windows PowerShell runs a UTF-8 byte order mark, without which it reads them in the ANSI code page (#172).
- Running scripts of GitHub Actions steps with `shell: cmd`, called with a wrong file name and quoting (#172).
- Giving PowerShell scripts of GitHub Actions steps (`pwsh`, `powershell` and the Windows default) the exit code they give, or else the one of the last program they ran, as GitHub does, instead of 0 or 1 (#172).
- Adding `gpu` to `setupRunner`, the GPUs dedicated to the engine of the worker, built with `work/resources::|gpu`, `|gpu_model` or `|gpu_spec`; containers declare theirs with `work/resources::|container_with_gpu` and `|service_container_with_gpu` (#142).
- Adding `|evidence(filesystem, path, name, kind)` to `cicd/artifact`: a file of a step pushed as evidence of `kind` (`sbom`, `vulnerability_report`, `test_report`, `license_report`, `other`) once commands succeed, usable in the `artifacts` of `stepOn`, `simpleStep` and their variants, so programs keep as evidence the reports their own tools produce, such as test reports or an SBOM from `cargo cyclonedx`. `Artifact` gains `evidence`, and `unpack` gives it (#176).
- Adding `source` to `setupRunner`, `simpleStep` and their variants, the source the run of the worker builds from, as the program declares it with `work/resources/source::|source` (#178).

## [v0.11.1] (2026-11-06)

- Adding `cicd/artifact`: `Artifact`, `|artifact(filesystem, path, name)` for the files of a directory and `|artifact_file` for a single file, and `artifacts` on `stepOn`, `simpleStep` and their variants, pushed as run artifacts of api.melodium.tech once commands succeed, each in a track of its own, before the step finishes; an artifact that cannot be pushed only logs a warning (#155).
- Adding `cicd/cache`: `Cache` and `|cache(filesystem, path, name)`, a directory of a volume, or of the local file system of the engine, restored before the commands of a step and saved once they succeed, a miss and a failed save only logging warnings. `stepOn`, `simpleStep` and their variants take a `cache`, and their `Cached` variants (`stepOnCached`, `simpleStepCached`...) take its name on a `cache_name` input, for names computed by programs. `step` finishes once the cache is saved (#154).
- Giving `max_duration` of `simpleStep` and `simpleStepWithInput` (and their terminable variants) to their worker, which kept the default of one hour.
- Adding `tags` to `simpleStep` and `simpleStepWithInput` (and their terminable variants), hints given with the worker request, such as `name=build`.
- Raising the storage of the container of `simpleStep` and `simpleStepWithInput` (and their terminable variants) to the size of its `/mnt/data` volume when `out_storage` is larger, instead of having the request refused.

## [v0.11.0] (2026-10-15)

- No longer depending on async-std, which is discontinued (#104).
- Taking the status tokens (`github_token`, `gitlab_token`) as constant secrets, by default `env:MELODIUM_SECRET_GITHUB_TOKEN` and `env:MELODIUM_SECRET_GITLAB_TOKEN`, the `CicdDispatchEngine` API token and pull secrets as secrets, and giving steps `secret_variables` (#136).
- Fixing `simpleStep` and `simpleStepWithInput` (and their terminable variants) giving the step container its CPU as memory and its memory as CPU (#148).
- Documenting what `edition` and `tags` mean in `setupRunner`: the edition is the one of the engine and none means any edition suits, tags are hints (#143).
- Adding the `system` parameter to `setupRunner`, to request an operating system or an exact machine image for the worker (#141).
- Breaking: `simpleStep` and its variants give no architecture to their container when `arch` is none, instead of `arm64`, so the container runs on the architecture of its worker (#141).

## [v0.10.4] (2026-09-24)

- No changes in this crate.

## [v0.10.3] (2026-09-08)

- Adapting to `melodium-common`'s new panic-free value casting and packed-array APIs (no behavior change).

## [v0.10.2] (2026-08-04)

- Fixing `simpleStepTerminable`/`simpleStepTerminableWithInput` hanging the whole engine when the runner fails to dispatch.
- Fixing `stepOnTerminableWithInput` reporting `finished` before its `data` stream had fully drained, which could truncate `out_file`.
- Sequencing GitHub/GitLab status reporting so a state change can no longer race with, and be dropped alongside, the previous one.
- Adding a summary error log when a step's commands exit with a non-zero code.

## [v0.10.1] (2026-05-29)

- No changes in this crate.

## [v0.10.0] (2026-03-02)

- Migrating to new logging system, removing dedicated logging mel file.
- Adding report links for GitHub and GitLab services.
- Exposing running IDs.
- Enabling reporting for distributed execution.

## [v0.9.2] (2026-01-15)

- Fixing `in_*` variable handling in steps.
- Internal cleanup.

## [v0.9.1]

- Adding terminable steps.

## [v0.9.0]

First release.
