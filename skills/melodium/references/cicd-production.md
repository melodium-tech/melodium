# Production CI/CD Pipelines

What to decide and what to watch for when a whole project CI runs on api.melodium.tech, as of Mélodium 0.11.2. Read it with the [GitLab CI](gitlab-migration.md) or [GitHub Actions](github-migration.md) migration guide, which map the concepts one by one.

---

## Method

1. **Inventory.** List every job with its image, variables, `needs`, artifacts, caches, services, rules and publishing credentials. Expand includes and templates first (GitLab gives the merged configuration with its CI lint).
2. **Sort out what cannot move.** `distant` workers of api.melodium.tech run Linux systems. Jobs needing macOS, Windows or privileged containers stay on the original CI, fed with what the program built.
3. **Group jobs by toolchain, not one job per worker.** See [Workers](#workers).
4. **Write the entrypoints.** Usually `main` (each push), `full` (default branch, tags) and `release`. Rules on branches and tags stay in the CI configuration, which chooses the entrypoint.
5. **Pass lists and versions as parameters.** A list of packages or tests copied in the program drifts from the original one. Give the CI variable to the program (`--tests "$TESTS"`).
6. **Run both side by side**, on demand (a CI variable), before removing the original jobs.
7. **Compare job by job**: features, profiles, exported variables, check commands. Do it with a script reading both sides, not by eye.

---

## Workers

`simpleStep` starts one worker per step. It suits short independent jobs. For compiled projects, set a worker up once with `setupRunner` and run the steps one after another with `stepOn`:

- the toolchain is installed and the dependencies are compiled once,
- files stay in the volumes from one step to the next,
- fewer machines start at the same time.

Cloud accounts limit how many machines of a type run at once, and a request beyond the limit fails, it is not queued. Do not trigger every target together: chain targets in a few lanes, each target starting when the previous one is finished, successful or not.

- `max_duration` of `setupRunner` is 3600 seconds by default, for all the steps of the worker.
- The storage of the worker must exceed the sum of its volumes.
- `name` becomes a host name with the `compose` location: use letters, digits and `-`.
- The job that runs `melodium` waits for everything: raise its own timeout as well, and give it enough memory if binaries go through it.

### Outputs when things go wrong

- A step that is never triggered still emits `finished`, and so does `checkVulnerabilities`. Before chaining on `finished`, join it with the trigger of the step (`waitBlock`), else the next step runs on a worker that is not ready.
- When `setupRunner` fails, outputs of later steps close without a value. `uncheck` turns that into an event.
- `one` has the inputs `a` and `b` only and emits on the first received. `waitBlock` emits when both are received. Nest them for more.
- `stop_on_failure` is `true` by default: the first failing step stops the worker. Set it to `false` for steps that must not prevent the next ones.
- Always stop the runner, also when setup or a step fails.

---

## Sources

Fetch the commit by its SHA: a branch name can move between two workers of the same pipeline.

```sh
git init --quiet /source
cd /source
git remote add origin "$REPOSITORY_URL"
git fetch --quiet --depth 1 origin "$SHA"
git checkout --quiet FETCH_HEAD
```

Declare the same commit with `work/resources/source::|source(repository, revision, reference, path)`, given to `source` of `setupRunner` or `simpleStep`. The run then tells what it was built from.

---

## Caches and archives

`cicd/cache::|cache(filesystem, path, name)` restores a directory of a volume before the commands and saves it once they succeed. A miss only logs a warning. Put what is long to install in it, and install only if it is absent:

```sh
test -x "$TOOLCHAIN/bin/tool" || install_tool
```

Put the versions of the toolchain in the cache name, so changing one starts from an empty cache.

Containers of workers may not be allowed to change the mode of files owned by someone else. `tar` run by root restores the owners of the archive, then fails with `Cannot change mode to ...: Operation not permitted`. Set `TAR_OPTIONS=--no-same-owner`, which also applies to the scripts calling `tar`.

---

## Evidence and vulnerabilities

Reports are pushed as evidence of the run with `cicd/artifact::|evidence(filesystem, path, name, kind)` in the `artifacts` of a step. Kinds are `sbom`, `vex`, `vulnerability_report`, `test_report`, `license_report` and `other`.

`cicd/steps::checkVulnerabilities` looks for the known vulnerabilities of an SBOM pushed by an earlier step of the run:

- Without `fail_on`, it only reports. Start this way, look at the findings, then set `fail_on` (`|critical()`, `|high()`, `|medium()`, `|low()`).
- `on_unavailable` tells what to do when the answer cannot be obtained (`|warn()` or `|fail()`).
- What does not affect the project is told by an OpenVEX file, pushed as `vex` evidence and given in `vex`.
- Make the SBOM with the features and platforms that are shipped. The default ones can miss dependencies.

Artifacts, evidence and caches are pushed only when the commands succeed, and only in runs of api.melodium.tech. Local runs log a warning instead.

---

## Statuses on GitLab

`setServiceState`, used by `simpleStep`, has two limits in 0.11.2:

- final states wait for `running`, which never comes when the worker cannot be set up, so the status and its pipeline stay pending,
- a state refused by GitLab with `409` (another status of the commit being updated) is not sent again. It happens when many steps report together.

Pipelines with many steps should report through a treatment of their own, posting to `/projects/:id/statuses/:sha`, trying again on `409`, and posting `failed` when `success` closes without a value.

`melodium run` ends with `0` even if steps failed. Failures show through the statuses. A later job of the CI that publishes something has to check for itself that the program succeeded, for example with a file the program writes at the very end.

---

## Shell scripts in Mélodium strings

- `${{...}}` strings end at the first `}}`. When the script contains `}}`, use more braces on both sides: `${{{{...}}}}`. Whatever their number, put a space or a line break between the braces of the string and a script starting with `{` or ending with `}`, such as one ending with `{setup}`.
- `|format` replaces `{name}`: shell expansions such as `${VAR}` conflict with it. Write `$VAR`, or keep `|format` for a short wrapper and give the script as one of its entries.
- Start scripts with `set -e`, and with `set -o pipefail` when they pipe to `tee`. `pipefail` needs `bash`.

---

## Template

One worker, its sources, an SBOM, the vulnerability check and tests with their report. Dependencies in `Compo.toml`: `std`, `cicd`, `process`, `work`.

```mel
use cicd/artifact::|evidence
use cicd/cache::Cache
use cicd/cache::|cache
use cicd/runners::CicdDispatchEngine
use cicd/runners::CicdRunnerEngine
use cicd/runners::setupRunner
use cicd/runners::stopRunner
use cicd/steps::checkVulnerabilities
use cicd/steps::stepOn
use cicd/vulnerability::OnUnavailable
use cicd/vulnerability::|warn
use process/command::|command
use std/data/string_map::|entry
use std/data/string_map::|map
use std/engine/util::startup
use std/flow::one
use std/flow::uncheck
use std/flow::waitBlock
use std/ops/option::|wrap
use std/text/compose::|format
use work/resources::|container
use work/resources::|mount
use work/resources::|volume
use work/resources/source::Source
use work/resources/source::|source
use work/vulnerability::|evidence_file

treatment main(
    const repository_url: string,
    const sha: string,
    const ref: string,
    const location: string = "api"
)
  model cicd: CicdDispatchEngine(location=location)
  model runner: CicdRunnerEngine()
{
    startup()
    setupRunner[dispatcher=cicd, runner=runner](
        name="build",
        // For the engine, containers have their own.
        cpu=1000,
        memory=1000,
        storage=12000,
        max_duration=7200,
        volumes=[|volume("data", 10000)],
        containers=[|container("builder", 8000, 4000, 30000, _, [|mount("data", "/mnt/data")], "rust:1.98-trixie", _)],
        source=|wrap<Source>(|source(repository_url, sha, ref, ".ci"))
    )
    prepare: stepOn[runner=runner](
        name="prepare",
        executor_name=|wrap<string>("builder"),
        commands=[|command("bash", ["-c", |format(
            ${{set -ex
export CARGO_HOME=/mnt/data/cache/cargo
export TAR_OPTIONS=--no-same-owner
mkdir --parents "$CARGO_HOME" /mnt/data/out
test -x "$CARGO_HOME/bin/cargo-cyclonedx" || cargo install cargo-cyclonedx --version 0.5.10 --locked
git init --quiet /mnt/data/source
cd /mnt/data/source
git remote add origin "{repository_url}"
git fetch --quiet --depth 1 origin "{sha}"
git checkout --quiet FETCH_HEAD}},
            |map([|entry("repository_url", repository_url), |entry("sha", sha)])
        )])],
        cache=|wrap<Cache>(|cache(|wrap<string>("data"), "cache", "build-rust-1.98"))
    )
    sbom: stepOn[runner=runner](
        name="sbom",
        executor_name=|wrap<string>("builder"),
        commands=[|command("bash", ["-c", ${{set -ex
export CARGO_HOME=/mnt/data/cache/cargo
export PATH="$CARGO_HOME/bin:$PATH"
cd /mnt/data/source
cargo cyclonedx --format json --target all --override-filename sbom.cdx
mv sbom.cdx.json /mnt/data/out/}}])],
        artifacts=[|evidence(|wrap<string>("data"), "out/sbom.cdx.json", "sbom", "sbom")]
    )
    checkVulnerabilities[runner=runner](
        name="vulnerabilities",
        sbom=|evidence_file("sbom", "sbom.cdx.json"),
        on_unavailable=|wrap<OnUnavailable>(|warn()),
        stop_on_failure=false
    )
    test: stepOn[runner=runner](
        name="test",
        executor_name=|wrap<string>("builder"),
        commands=[|command("bash", ["-c", ${{set -exo pipefail
export CARGO_HOME=/mnt/data/cache/cargo
cd /mnt/data/source
cargo test --locked 2>&1 | tee /mnt/data/out/tests.txt}}])],
        artifacts=[|evidence(|wrap<string>("data"), "out/tests.txt", "tests", "test_report")]
    )

    // `finished` is also emitted by steps never triggered.
    checked: waitBlock<void>()

    startup.trigger -> setupRunner.trigger,ready -> prepare.trigger,success -> sbom.trigger,success -> checkVulnerabilities.trigger,finished -> checked.a,awaited -> test.trigger
    sbom.success ----> checked.b

    // The runner is stopped once tests succeed, or as soon as they cannot anymore.
    notTested: uncheck<void>()
    ended: one<void>()
    stopRunner[runner=runner]()

    test.success -> ended.a,value -----------> stopRunner.trigger
    test.success -> notTested.value,uncheck -> ended.b
}
```

---

## Checking without the platform

- `melodium check .ci/Compo.toml <entrypoint>` for each entrypoint, then `melodium check --all`.
- `CicdDispatchEngine(location="compose")` runs workers with podman or docker compose. Artifacts, evidence, caches and other architectures are not available there.
- Point `MELODIUM_API_URL` at a small HTTP server refusing every request: the program must end, with every step reported as failed and nothing left pending.
- Run a step that fails on purpose, and look at what the steps after it do.
- Extract the shell scripts and give them to `bash -n`.
- Evaluate the rules of the remaining jobs for each kind of pipeline (branch, default branch, tag, with and without the new variables): a job whose `needs` names an absent job makes GitLab refuse the whole pipeline.

---

## Checklist

- [ ] Every original job is ported, kept on the original CI, or dropped on purpose
- [ ] Lists and versions come from one place
- [ ] Secrets go through `Secret<string>` and `MELODIUM_SECRET_*`, and their CI variables are masked
- [ ] Number of simultaneous workers within the limits of the provider
- [ ] Timeouts set on workers and on the job running `melodium`
- [ ] Every status gets a final state when a worker cannot start
- [ ] Runners stopped in every case
- [ ] Publishing happens only after everything it depends on succeeded
