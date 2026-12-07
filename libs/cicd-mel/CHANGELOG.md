
# Changelog

## [Unreleased]

- Adding `scanStep` and `scanStepCached` to `cicd/steps`, scanning what a program built on a runner with Trivy: a directory, a file such as a binary, or a container image archive (`cicd/scan::|directory`, `|file`, `|image_archive`). The scan writes a JSON vulnerability report listing every package, and a CycloneDX SBOM with package licenses converted from it, both pushed as evidence (`vulnerability_report`, `sbom`). The findings are then shown in the logs, and with `fail_on` (`|critical`, `|high`, `|medium`, `|low`) vulnerabilities of that severity or above make the step `vulnerable`, once the evidence is pushed. `ignore` leaves vulnerabilities out with a reason (`|ignored`), kept in the report as suppressed. A `cache` keeps the vulnerability database between scans. The scanner is a container of the runner, `|trivy_image()` giving Trivy 0.77.0 pinned by digest (#177).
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
