# Mélodium examples

Two tracks:

- **[`tutorial/`](tutorial/)**: a guided path through Mélodium's core concepts, one at a time, in increasing order of difficulty. Start at [`01_hello_melodium`](tutorial/01_hello_melodium/) if you are new to the language.
- **[`showcase/`](showcase/)**: a handful of larger, more convincing demos that combine several capabilities at once (remote LLMs, speech, distributed compute, CI/CD, supply chain evidence) without stopping to explain every concept along the way. Read these once the tutorial track feels comfortable.

Every example is a self-contained Mélodium project (`Compo.toml` + `.mel` files, except [tutorial/10](tutorial/10_distributed_computation/), a single standalone script, see its own README for why) with its own `README.md` explaining what it does and why it is built the way it is. **Run them from inside their own directory**, because examples that read or write files use paths relative to the current working directory:

```
cd tutorial/01_hello_melodium
melodium run Compo.toml [arguments...]
```

Running `melodium run tutorial/01_hello_melodium/Compo.toml` from somewhere else starts fine but will not find the example's data files. Examples with more than one entrypoint are run with `melodium run Compo.toml <entrypoint> [arguments...]`; see each example's `README.md` for its exact invocation.

## What you need to run each example

Installing Mélodium is enough for most of the tutorial. The table below lists everything else, so nothing is a surprise halfway through.

| Example | Beyond installing Mélodium |
|---|---|
| [tutorial/01](tutorial/01_hello_melodium/) | nothing |
| [tutorial/02](tutorial/02_flow_and_generics/) | nothing |
| [tutorial/03](tutorial/03_text_and_files/) | nothing (`sample.txt` is included) |
| [tutorial/04](tutorial/04_json_toolkit/) | nothing (`records.txt` is included) |
| [tutorial/05](tutorial/05_http_client/) | internet access (calls the public `jsonplaceholder.typicode.com`) |
| [tutorial/06](tutorial/06_http_server_api/) | a free TCP port (8080 by default) and `curl` to send requests |
| [tutorial/07](tutorial/07_sql_crud_api/) | **a reachable PostgreSQL database** |
| [tutorial/08](tutorial/08_javascript_transform/) | nothing (`students.jsonl` is included) |
| [tutorial/09](tutorial/09_process_pipeline/) | the `sort` command in `PATH` (standard on Linux, macOS, and Windows) |
| [tutorial/10](tutorial/10_distributed_computation/) | **a second Mélodium engine** started with `melodium dist`, in a second terminal |
| [tutorial/11](tutorial/11_signed_webhooks/) | a free TCP port (8080 by default), `curl` and `openssl` to send signed requests |
| [showcase/smart_llm_router](showcase/smart_llm_router/) | an LLM provider API key (`MELODIUM_SECRET_ANTHROPIC_API_KEY`) |
| [showcase/ai_voice_assistant](showcase/ai_voice_assistant/) | an LLM provider API key (`MELODIUM_SECRET_ANTHROPIC_API_KEY`); the `voice` entrypoint also needs an ElevenLabs key (`MELODIUM_SECRET_ELEVENLABS_API_KEY`), a working microphone, and downloads a Whisper model from HuggingFace on first run |
| [showcase/ci_pipeline](showcase/ci_pipeline/) | a Mélodium Services API token (`MELODIUM_API_TOKEN`) or a local `podman`/`docker compose` setup; `repo_url` defaults to a real public repo, so nothing else is required |
| [showcase/distributed_llm_cluster](showcase/distributed_llm_cluster/) | a Mélodium Services API token (`MELODIUM_API_TOKEN`); the worker downloads the Mistral 7B weights from HuggingFace, so no LLM provider API key is needed |
| [showcase/build_scan_provenance](showcase/build_scan_provenance/) | a Mélodium Services API token (`MELODIUM_API_TOKEN`); `curl`, Python 3 and OpenSSL 3 to verify the provenance once the run is over |
| [showcase/ci_failure_triage](showcase/ci_failure_triage/) | a Mélodium Services API token (`MELODIUM_API_TOKEN`) and an LLM provider API key (`MELODIUM_SECRET_ANTHROPIC_API_KEY`); both CI steps are self-contained (`python:3.13-slim`), so nothing else is required |

Examples that write output (`hello.txt`, `report.txt`, `summary.json`, `post.txt`, `grades.txt`, `sorted.txt`, ...) create those files in the directory you run them from.

## Capability inventory

The table below is a map of what Mélodium (and its standard library packages) can do, and which example(s) demonstrate it. It is not exhaustive: see the [Mélodium reference documentation](https://doc.melodium.tech/latest/en/) for the full standard library.

| Domain | Package(s) | Demonstrated in |
|---|---|---|
| Treatments, `Block`/`Stream`, connections, functions, `startup()` | language | [tutorial/01](tutorial/01_hello_melodium/) |
| Generic treatments with trait bounds | language | [tutorial/02](tutorial/02_flow_and_generics/) |
| Flow control: `filter`, `merge`, `generate`, `count`, `fill`, `trigger` | `std/flow` | [tutorial/02](tutorial/02_flow_and_generics/), [tutorial/03](tutorial/03_text_and_files/) |
| Arithmetic & comparison | `std/ops`, `std/ops/num` | [tutorial/02](tutorial/02_flow_and_generics/) |
| Text processing & regex | `std/text/compose`, `std/text/compare`, `regex` | [tutorial/03](tutorial/03_text_and_files/) |
| File I/O | `fs/local`, `fs/text` | [tutorial/03](tutorial/03_text_and_files/), [tutorial/08](tutorial/08_javascript_transform/), [tutorial/09](tutorial/09_process_pipeline/) |
| Structured data: `Map`, `StringMap` | `std/data/map`, `std/data/string_map` | [tutorial/03](tutorial/03_text_and_files/), [tutorial/06](tutorial/06_http_server_api/), [tutorial/07](tutorial/07_sql_crud_api/) |
| JSON parsing, validation, construction | `json` | [tutorial/04](tutorial/04_json_toolkit/) |
| HTTP client | `http/client` | [tutorial/05](tutorial/05_http_client/) |
| HTTP server, routing, `@HttpRequest` context | `http/server` | [tutorial/06](tutorial/06_http_server_api/) |
| SQL: connection pools, `fetch`, `execute` | `sql` | [tutorial/07](tutorial/07_sql_crud_api/) |
| Embedded JavaScript execution | `javascript` | [tutorial/08](tutorial/08_javascript_transform/), [showcase/smart_llm_router](showcase/smart_llm_router/), [showcase/ci_failure_triage](showcase/ci_failure_triage/) |
| External process execution | `process` | [tutorial/09](tutorial/09_process_pipeline/) |
| Distributed dataflow: running a treatment on another engine | `distrib` | [tutorial/10](tutorial/10_distributed_computation/), [showcase/distributed_llm_cluster](showcase/distributed_llm_cluster/) |
| Connection credentials for a remote engine | `work/access` | [tutorial/10](tutorial/10_distributed_computation/) |
| Credentials as secrets: `Secret<string>` parameters read from the environment or files, never shown in logs | language, `std/secret` | [tutorial/07](tutorial/07_sql_crud_api/), [tutorial/10](tutorial/10_distributed_computation/), [tutorial/11](tutorial/11_signed_webhooks/), [showcase/smart_llm_router](showcase/smart_llm_router/), [showcase/ai_voice_assistant](showcase/ai_voice_assistant/), [showcase/ci_failure_triage](showcase/ci_failure_triage/) |
| Webhook signatures and tokens: HMAC verification, constant-time token checks, secret headers | `crypto`, `http/server` | [tutorial/11](tutorial/11_signed_webhooks/) |
| On-demand cloud workers | `work/distant` | [showcase/distributed_llm_cluster](showcase/distributed_llm_cluster/) |
| Container resources: architecture, service containers | `work/resources` | [showcase/ci_pipeline](showcase/ci_pipeline/) |
| Remote LLM chat (streaming & non-streaming) | `ml/remote/llm` | [showcase/ai_voice_assistant](showcase/ai_voice_assistant/), [showcase/distributed_llm_cluster](showcase/distributed_llm_cluster/), [showcase/smart_llm_router](showcase/smart_llm_router/), [showcase/ci_failure_triage](showcase/ci_failure_triage/) |
| Local speech-to-text (Whisper) & remote text-to-speech | `ml/models/whisper`, `ml/remote/tts`, `record/audio` | [showcase/ai_voice_assistant](showcase/ai_voice_assistant/) |
| HuggingFace Hub model download | `ml/repos/hf` | [showcase/ai_voice_assistant](showcase/ai_voice_assistant/) |
| CI/CD pipelines, containerised steps, service containers | `cicd` | [showcase/ci_pipeline](showcase/ci_pipeline/), [showcase/ci_failure_triage](showcase/ci_failure_triage/) |
| Scans of what programs build, SBOMs and vulnerability reports kept as evidence, declared sources, provenance | `cicd/steps::scanStep`, `cicd/artifact::\|evidence`, `work/resources/source` | [showcase/build_scan_provenance](showcase/build_scan_provenance/) |

Packages with no dedicated example: `audio` (decode/encode/resample audio formats, used indirectly wherever `record/audio` is), `net` (IP address handling, used throughout as plumbing for `http`/`distrib`), `encoding` (byte↔string conversion, used throughout), `vault` (secrets read from HashiCorp Vault or OpenBao, given as `vault:` locators wherever a `Secret<string>` is expected).

## A note on verification

Most tutorial examples were checked with `melodium check` and actually run with `melodium run`, real logging included: see each README's *Runtime behaviour* section for specifics. If you hit something that looks wrong while adapting these examples, run them with real logging before assuming your graph is correct: `melodium check` only verifies types, not runtime behaviour.
