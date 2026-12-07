# Build, scan, and verify provenance

Builds a Rust binary and a container image holding it, scans both, keeps the SBOMs and vulnerability reports as evidence on api.melodium.tech, and verifies the provenance api.melodium.tech signs for the run.

> **Requirements:** a Mélodium Services API token (`MELODIUM_API_TOKEN`), and `curl`, Python 3 and OpenSSL 3 to verify the provenance. Evidence and provenance are kept by api.melodium.tech, so this example does not run on a local compose setup. `repository` defaults to a real, public repository.

## What it does

```
export MELODIUM_API_TOKEN="my-api-token"
melodium run --api-report Compo.toml
```

`repository` defaults to [`sharkdp/hexyl`](https://github.com/sharkdp/hexyl) at its `v0.17.0` tag. Another single-binary Rust crate builds the same way:

```
melodium run --api-report Compo.toml \
  --repository "https://gitlab.com/your-group/your-project.git" \
  --revision "$CI_COMMIT_SHA" \
  --reference "refs/heads/main" \
  --binary "your-binary"
```

One runner holds every step, sharing the volume `data` at `/mnt/data`:

- **build**: `rust:1.94-alpine`; `cargo auditable build --release`. [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable) embeds the list of crates in the binary, which is how a scanner knows what a Rust binary contains. The binary is pushed as an artifact.
- **image**: Buildah, without a daemon and without privileges: the binary is copied on `alpine:3.22` and the image is saved as an archive (`docker-archive`), pushed as an artifact.
- **scans**: `scanStep`, once for the binary (`|file`) and once for the image archive (`|image_archive`), in a Trivy container pinned by digest (`|trivy_image()`). Each scan pushes a CycloneDX SBOM (`binary-sbom`, `image-sbom`) and a vulnerability report (`binary-vulnerabilities`, `image-vulnerabilities`) as evidence, shows the findings in the logs of its step, and fails on critical vulnerabilities (`fail_on`).

The scan of the binary runs as soon as it is built, alongside the image. The runner stops once nothing runs on it anymore.

The program declares the source it builds from with `work/resources/source::|source`, given to `setupRunner`: `repository`, `revision` and `reference`.

## Verifying the provenance

Once the run is over and its machine released, api.melodium.tech writes and signs one statement for each run that pushed artifacts: an [in-toto Statement](https://github.com/in-toto/attestation/blob/main/spec/v1/statement.md) with a [SLSA Provenance](https://slsa.dev/spec/v1.0/provenance) predicate, in a [DSSE](https://github.com/secure-systems-lab/dsse/blob/master/envelope.md) envelope signed with Ed25519. Artifacts belong to the run that pushed them, here the run of the runner, whose id its page on [Cadence.CI](https://cadence.ci/) shows.

```
./verify-provenance.sh <run id of the runner> hexyl
```

The script fetches the statement and the keys api.melodium.tech publishes (`GET /provenance/keys`), checks the signature with OpenSSL against the key the signature names, then lists what the statement covers, and tells for each file given whether it is one of its subjects, by SHA-256. A changed statement fails with `Signature Verification Failure`, and a file it does not cover makes the script exit with code 1.

```
signed with cadence-ci-...
Signature Verified Successfully
run 3f1c...
source {"repository": "https://github.com/sharkdp/hexyl.git", "revision": "8eb6d4771ce1ec7af65d06bd335457783b77d557", "reference": "refs/tags/v0.17.0", "path": null, "origin": "program"}
  5e0b...  hexyl/hexyl
  9a41...  hexyl-image.tar/image.tar
  c2d7...  binary-sbom/sbom.cdx.json (sbom evidence)
  ...
hexyl: hexyl/hexyl
```

The script needs nothing from Mélodium: whoever receives the binary can check it the same way.

## What the platform guarantees, and what the program decides

api.melodium.tech guarantees:

- **Provenance the run cannot forge.** The statement is signed with a key of the platform the run never holds. Everything in it comes from what api.melodium.tech recorded itself, or from what the worker reported before the program started: the container images by the digest they were created from (the scanner included), the machine image, the build of the engine, the program.
- **Digests of its own.** Runs declare the SHA-256 of what they upload; api.melodium.tech reads each file back once and hashes it before it goes in a statement, and leaves out, with the reason, a file that does not match.
- **Evidence kept.** Evidence is always locked, never deleted before it expires, and kept at least as long as the compliance records of the run, whatever the retention of the artifact says. An SBOM must be CycloneDX or SPDX JSON.
- **Retention and Object Lock.** Compliance records (the provenance, the inventory of the environment, logs, the program) and evidence are kept for the compliance retention of the plan, which only ever grows for records already written, and locked in storage for that time where the storage supports it.

The program decides:

- **What is scanned.** Only the program knows what its product is: here the binary and the image, not the build tools around them.
- **The thresholds.** `fail_on` and the vulnerabilities ignored, each with its reason, kept in the report.
- **The source.** The source declared by the program is its claim, marked with the `program` origin in the provenance: the program could declare anything. Runs launched by jobs will get their source from their trigger instead, recorded by the platform.

## How it is built

| Model | Type | Purpose |
|---|---|---|
| `dispatcher` | `CicdDispatchEngine` | Spawns the runner on Mélodium Services |
| `runner` | `CicdRunnerEngine` | Runs every step on the runner |

```
startup ──▶ setupRunner ──▶ build ──┬──▶ image ──▶ scan image ──┐
                                     └──▶ scan binary ───────────┴──▶ stopRunner
```

| Step | Executor | Pushes |
|---|---|---|
| `build` | `rust` | `hexyl` |
| `image` | `buildah` | `hexyl-image.tar` |
| `binary` (scan) | `scanner` | `binary-sbom`, `binary-vulnerabilities` (evidence) |
| `image` (scan) | `scanner` | `image-sbom`, `image-vulnerabilities` (evidence) |
