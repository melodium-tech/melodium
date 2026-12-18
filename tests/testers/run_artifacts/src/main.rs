//! Programs run by api.melodium.tech push files of directories, and single files, as run
//! artifacts, and fetch them back, assembled in Mélodium (`work/artifact`): each file in a track
//! of its own, read, searched for revealed secret values with its path, and uploaded in parts
//! while it is read; fetched files are downloaded with resumption and checked against their
//! sha256, a file that differs being removed. Steps push their artifacts once their commands
//! succeed. No presigned URL or token appears in what runs show.
//!
//! The API and storage are a mock following the contract of api.melodium.tech (artifacts whose
//! files go through upload sessions), refusing a part once and cutting a download once.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use tester::{melodium, temp_file, temp_path};

const PUSH_SCRIPT: &str = include_str!("../../../run_artifacts_push.mel");
const FILE_SCRIPT: &str = include_str!("../../../run_artifacts_file.mel");
const FETCH_SCRIPT: &str = include_str!("../../../run_artifacts_fetch.mel");
const STEP_SCRIPT: &str = include_str!("../../../run_artifacts_step.mel");
const EVIDENCE_SCRIPT: &str = include_str!("../../../run_artifacts_evidence.mel");
const SBOM_SCRIPT: &str = include_str!("../../../run_artifacts_sbom.mel");
const GATE_SCRIPT: &str = include_str!("../../../run_artifacts_gate.mel");

const RUN_ID: &str = "15515515-0155-0155-0155-155155155155";
const RUN_TOKEN: &str = "cad_v_run-artifacts-run-token";
const SIGNATURE: &str = "presigned-signature-sentinel";
const MIB: u64 = 1024 * 1024;

/// File of an artifact, as stored.
#[derive(Clone)]
struct File {
    sha256: String,
    object: String,
}

/// Artifact of the run.
#[derive(Clone, Default)]
struct Artifact {
    request: Value,
    complete: bool,
    opened: Vec<String>,
    files: std::collections::BTreeMap<String, File>,
}

/// Upload session.
#[derive(Default)]
struct Upload {
    artifact_id: String,
    path: String,
    presigned: Vec<u64>,
    parts: HashMap<u64, Vec<u8>>,
    tags: HashMap<u64, String>,
}

#[derive(Default)]
struct State {
    /// Requests received, as method and path without the query, with their authorization.
    requests: Vec<(String, Option<String>)>,
    artifacts: HashMap<String, Artifact>,
    objects: HashMap<String, Vec<u8>>,
    uploads: HashMap<String, Upload>,
    aborted: Vec<String>,
    /// Parts whose first upload was refused, to be retried.
    refused_parts: Vec<String>,
    /// Objects whose first download was cut.
    cut_downloads: Vec<String>,
    /// Requests for vulnerabilities received.
    matches: Vec<Value>,
    /// How many of them are still to answer with 503, and the delay told then.
    unavailable: (usize, u32),
}

/// Mock of the API and of storage.
struct Mock {
    address: String,
    state: Arc<Mutex<State>>,
}

/// Request received by the mock.
struct Request {
    method: String,
    path: String,
    query: String,
    authorization: Option<String>,
    range: Option<usize>,
    body: Vec<u8>,
}

/// Reads a request, answering `100 Continue` when asked to, with a body of known length or
/// chunked.
fn read_request(stream: &mut TcpStream, reader: &mut impl BufRead) -> Request {
    let mut request_line = String::new();
    let _ = reader.read_line(&mut request_line);
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let target = parts.next().unwrap_or_default().to_string();
    let (path, query) = match target.split_once('?') {
        Some((path, query)) => (path.to_string(), query.to_string()),
        None => (target, String::new()),
    };
    let mut authorization = None;
    let mut range = None;
    let mut length = 0;
    let mut chunked = false;
    let mut expect = false;
    loop {
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            let value = value.trim();
            if name.eq_ignore_ascii_case("authorization") {
                authorization = Some(value.to_string());
            } else if name.eq_ignore_ascii_case("content-length") {
                length = value.parse().unwrap_or(0);
            } else if name.eq_ignore_ascii_case("transfer-encoding") {
                chunked = value.eq_ignore_ascii_case("chunked");
            } else if name.eq_ignore_ascii_case("expect") {
                expect = value.eq_ignore_ascii_case("100-continue");
            } else if name.eq_ignore_ascii_case("range") {
                range = value
                    .strip_prefix("bytes=")
                    .and_then(|range| range.strip_suffix('-'))
                    .and_then(|start| start.parse().ok());
            }
        }
    }
    if expect {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    let mut body = Vec::new();
    if chunked {
        loop {
            let mut size = String::new();
            let _ = reader.read_line(&mut size);
            let size = usize::from_str_radix(size.trim(), 16).unwrap_or(0);
            if size == 0 {
                let mut end = String::new();
                let _ = reader.read_line(&mut end);
                break;
            }
            let mut chunk = vec![0; size];
            let _ = reader.read_exact(&mut chunk);
            body.extend(chunk);
            let mut end = String::new();
            let _ = reader.read_line(&mut end);
        }
    } else {
        body = vec![0; length];
        let _ = reader.read_exact(&mut body);
    }
    Request {
        method,
        path,
        query,
        authorization,
        range,
        body,
    }
}

fn presigned(address: &str, path: &str, method: &str) -> Value {
    json!({
        "method": method,
        "url": format!("{address}{path}?X-Amz-Expires=900&X-Amz-Signature={SIGNATURE}"),
        "headers": {}
    })
}

/// Answers a request to the API, or `None` for storage.
fn api(state: &mut State, base: &str, request: &Request, next: &mut usize) -> Option<(u16, Value)> {
    let authorized = request.authorization.as_deref() == Some(&format!("Bearer {RUN_TOKEN}"));
    // Stable addresses, read by runs of the organization.
    if let Some(address) = request.path.strip_prefix("/artifacts/") {
        let (run, name) = address.split_once('/').unwrap_or_default();
        let found = state
            .artifacts
            .values()
            .find(|artifact| artifact.complete && artifact.request["name"] == name);
        return Some(match found {
            Some(artifact) if authorized && run == RUN_ID && request.query == "manifest" => {
                let files: Vec<Value> = artifact
                    .files
                    .iter()
                    .map(|(path, file)| {
                        json!({
                            "path": path,
                            "size": state.objects[&file.object].len(),
                            "sha256": file.sha256,
                            "media_type": "application/octet-stream",
                            "download": presigned(base, &format!("/storage/{}", file.object), "GET"),
                        })
                    })
                    .collect();
                (200, json!({"artifact": {"name": name}, "files": files}))
            }
            _ => (404, json!({"error": "The artifact does not exist"})),
        });
    }
    let path = request
        .path
        .strip_prefix(&format!("/execution/run/{RUN_ID}/"))?;
    if !authorized {
        return Some((403, json!({"error": "not this run's machine token"})));
    }
    let body: Value = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
    let segments: Vec<&str> = path.split('/').collect();
    Some(match (request.method.as_str(), segments.as_slice()) {
        ("POST", ["artifacts"]) => {
            // As api.melodium.tech, refusing kinds of evidence it does not know.
            let kinds = [
                "sbom",
                "vulnerability_report",
                "test_report",
                "license_report",
                "other",
                "vex",
            ];
            if !(body["evidence"].is_null()
                || kinds.contains(&body["evidence"].as_str().unwrap_or_default()))
            {
                return Some((
                    400,
                    json!({"error": format!("unknown evidence kind {}", body["evidence"])}),
                ));
            }
            *next += 1;
            let artifact_id = format!("00000000-0000-0000-0001-{:012}", *next);
            state.artifacts.insert(
                artifact_id.clone(),
                Artifact {
                    request: body,
                    ..Default::default()
                },
            );
            (200, json!({"artifact_id": artifact_id}))
        }
        ("POST", ["artifacts", artifact_id, "complete"]) => {
            let Some(artifact) = state.artifacts.get_mut(*artifact_id) else {
                return Some((403, json!({"error": "not an artifact of this run"})));
            };
            if artifact.files.is_empty() || artifact.files.len() != artifact.opened.len() {
                return Some((400, json!({"error": "no file, or a file not completed"})));
            }
            artifact.complete = true;
            (
                200,
                json!({
                    "id": artifact_id,
                    "name": artifact.request["name"],
                    "state": "complete",
                    "files": artifact.files.keys().collect::<Vec<_>>(),
                }),
            )
        }
        ("POST", ["storage", "uploads"]) => {
            let file = &body["purpose"]["artifact_file"];
            let artifact_id = file["artifact_id"].as_str().unwrap_or_default();
            let path = file["path"].as_str().unwrap_or_default();
            let Some(artifact) = state.artifacts.get_mut(artifact_id) else {
                return Some((403, json!({"error": "not an artifact of this run"})));
            };
            if artifact.opened.iter().any(|opened| opened == path) {
                return Some((409, json!({"error": "path already opened"})));
            }
            artifact.opened.push(path.to_string());
            *next += 1;
            let upload_id = format!("00000000-0000-0000-0000-{:012}", *next);
            state.uploads.insert(
                upload_id.clone(),
                Upload {
                    artifact_id: artifact_id.to_string(),
                    path: path.to_string(),
                    ..Default::default()
                },
            );
            (200, json!({"upload_id": upload_id, "upload": "parts"}))
        }
        ("POST", ["storage", "uploads", upload_id, "parts"]) => {
            let Some(upload) = state.uploads.get_mut(*upload_id) else {
                return Some((403, json!({"error": "not an upload this run opened"})));
            };
            let first = body["first"].as_u64().unwrap_or(0);
            let count = body["count"].as_u64().unwrap_or(0);
            let part_size = body["part_size"].as_u64().unwrap_or(0);
            if !(1..=64).contains(&count)
                || first == 0
                || !(5 * MIB..=5 * 1024 * MIB).contains(&part_size)
            {
                return Some((400, json!({"error": "invalid batch"})));
            }
            let parts: Vec<Value> = (first..first + count)
                .map(|number| {
                    upload.presigned.push(number);
                    json!({
                        "part_number": number,
                        "request": presigned(base, &format!("/storage/{upload_id}/part/{number}"), "PUT"),
                    })
                })
                .collect();
            (200, json!({"tag_header": "etag", "parts": parts}))
        }
        ("POST", ["storage", "uploads", upload_id, "complete"]) => {
            let Some(upload) = state.uploads.remove(*upload_id) else {
                return Some((403, json!({"error": "not an upload this run opened"})));
            };
            let mut parts: Vec<(u64, String)> = body["parts"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|part| {
                    (
                        part["part_number"].as_u64().unwrap_or(0),
                        part["etag"].as_str().unwrap_or_default().to_string(),
                    )
                })
                .collect();
            parts.sort();
            let whole = parts.iter().enumerate().all(|(index, (number, etag))| {
                *number == index as u64 + 1 && upload.tags.get(number) == Some(etag)
            });
            let content: Vec<u8> = parts
                .iter()
                .flat_map(|(number, _)| upload.parts.get(number).cloned().unwrap_or_default())
                .collect();
            if !whole || parts.is_empty() || body["size"].as_u64() != Some(content.len() as u64) {
                return Some((400, json!({"error": "missing parts, or another size"})));
            }
            let sha256 = body["sha256"].as_str().unwrap_or_default().to_string();
            state.objects.insert(upload_id.to_string(), content);
            state
                .artifacts
                .get_mut(&upload.artifact_id)
                .unwrap()
                .files
                .insert(
                    upload.path.clone(),
                    File {
                        sha256,
                        object: upload_id.to_string(),
                    },
                );
            (
                200,
                json!({"artifact_file": {"artifact_id": upload.artifact_id, "path": upload.path}}),
            )
        }
        ("POST", ["storage", "uploads", upload_id, "abort"]) => {
            state.uploads.remove(*upload_id);
            state.aborted.push(upload_id.to_string());
            (200, json!({"success": true}))
        }
        ("POST", ["vulnerabilities"]) => {
            state.matches.push(body);
            if state.unavailable.0 > 0 {
                state.unavailable.0 -= 1;
                return Some((503, json!("the matcher is down")));
            }
            (200, report())
        }
        _ => (404, json!({"error": "not found"})),
    })
}

/// Starts a mock of the API giving artifacts, and of storage.
fn api_server() -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let state = Arc::new(Mutex::new(State::default()));

    let shared = Arc::clone(&state);
    let base = address.clone();
    std::thread::spawn(move || {
        let next = Arc::new(Mutex::new(0));
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let shared = Arc::clone(&shared);
            let base = base.clone();
            let next = Arc::clone(&next);
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let request = read_request(&mut stream, &mut reader);
                let mut state = shared.lock().unwrap();
                state.requests.push((
                    format!("{} {}", request.method, request.path),
                    request.authorization.clone(),
                ));

                if let Some((status, body)) =
                    api(&mut state, &base, &request, &mut next.lock().unwrap())
                {
                    let retry_after = match status {
                        503 => format!("Retry-After: {}\r\n", state.unavailable.1),
                        _ => String::new(),
                    };
                    drop(state);
                    let body = body.to_string();
                    let _ = write!(
                        stream,
                        "HTTP/1.1 {status} {}\r\n{retry_after}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        if status == 200 { "OK" } else { "Refused" },
                        body.len()
                    );
                    return;
                }

                let target = request.path.strip_prefix("/storage/").unwrap_or_default();
                let mut cut = false;
                let mut etag = None;
                let (status, body): (&str, Vec<u8>) = if !request
                    .query
                    .contains(&format!("X-Amz-Signature={SIGNATURE}"))
                {
                    (
                        "403 Forbidden",
                        b"<Error><Code>AccessDenied</Code></Error>".to_vec(),
                    )
                } else if request.method == "PUT" {
                    match target.split_once("/part/") {
                        // The first upload of the second part is refused, then accepted.
                        Some((_, "2")) if !state.refused_parts.contains(&target.to_string()) => {
                            state.refused_parts.push(target.to_string());
                            (
                                "503 Service Unavailable",
                                b"<Error><Code>SlowDown</Code></Error>".to_vec(),
                            )
                        }
                        Some((upload_id, number)) => {
                            let number: u64 = number.parse().unwrap_or(0);
                            match state.uploads.get_mut(upload_id) {
                                Some(upload) if upload.presigned.contains(&number) => {
                                    let tag = format!("\"part-{number}-{}\"", request.body.len());
                                    upload.parts.insert(number, request.body.clone());
                                    upload.tags.insert(number, tag.clone());
                                    etag = Some(tag);
                                    ("200 OK", Vec::new())
                                }
                                _ => (
                                    "403 Forbidden",
                                    b"<Error><Code>AccessDenied</Code></Error>".to_vec(),
                                ),
                            }
                        }
                        None => ("404 Not Found", Vec::new()),
                    }
                } else {
                    let content = state.objects.get(target).cloned().unwrap_or_default();
                    etag = Some(format!("\"object-{}\"", content.len()));
                    let start = request.range.unwrap_or(0);
                    // The first download of each object is cut halfway.
                    if !state.cut_downloads.contains(&target.to_string())
                        && start == 0
                        && content.len() > 1
                    {
                        state.cut_downloads.push(target.to_string());
                        cut = true;
                    }
                    if start > 0 {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 206 Partial Content\r\nETag: {}\r\nContent-Range: bytes {start}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            etag.unwrap(),
                            content.len() - 1,
                            content.len(),
                            content.len() - start
                        );
                        let _ = stream.write_all(&content[start..]);
                        return;
                    }
                    ("200 OK", content)
                };
                drop(state);

                let etag = etag
                    .map(|etag| format!("ETag: {etag}\r\n"))
                    .unwrap_or_default();
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\n{etag}Content-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                if cut {
                    let _ = stream.write_all(&body[..body.len() / 2]);
                    let _ = stream.flush();
                } else {
                    let _ = stream.write_all(&body);
                }
            });
        }
    });

    Mock { address, state }
}

/// Fresh volume directory, holding `site` with the files given.
fn volume(name: &str, files: &[(&str, Vec<u8>)]) -> PathBuf {
    let path = temp_path("run_artifacts", name);
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(path.join("site")).unwrap();
    for (file, content) in files {
        let file = path.join("site").join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }
    path
}

/// Files of a render, one of them needing two parts.
fn site() -> Vec<(&'static str, Vec<u8>)> {
    // Barely compressible content.
    let mut state: u64 = 0x2545F4914F6CDD1D;
    let mut noise = Vec::with_capacity(12 * MIB as usize);
    for _ in 0..12 * MIB {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        noise.push(state as u8);
    }
    vec![
        ("index.html", b"<h1>Report</h1>".to_vec()),
        ("assets/css/main.css", b"h1 { color: teal; }".to_vec()),
        ("assets/data.bin", noise),
    ]
}

/// Runs `script` with the volume `data` at `volume`, configured as on an api.melodium.tech worker
/// when an API address is given, and as elsewhere otherwise.
fn run(script: &Path, api: Option<&str>, volume: &Path, args: &[&str]) -> Output {
    let mut command: Command = melodium();
    command
        .arg("run")
        .arg(script)
        .args(args)
        .current_dir(volume)
        .env_remove("MELODIUM_API_URL")
        .env_remove("MELODIUM_API_TOKEN")
        .env_remove("MELODIUM_RUN_ID")
        .env("MELODIUM_RUN_VOLUMES", "data")
        .env("MELODIUM_RUN_VOLUME_data", volume);
    if let Some(address) = api {
        command
            .env("MELODIUM_API_URL", address)
            .env("MELODIUM_API_TOKEN", RUN_TOKEN)
            .env("MELODIUM_RUN_ID", RUN_ID);
    }
    command.output().unwrap()
}

fn assert_contains(text: &str, expected: &str) {
    assert!(
        text.contains(expected),
        "expected {:?} in:\n{}",
        expected,
        text
    );
}

/// Checks that what a run shows holds no credential.
fn assert_no_credentials(output: &Output) {
    for text in [&output.stdout, &output.stderr] {
        let text = String::from_utf8_lossy(text);
        for credential in [SIGNATURE, RUN_TOKEN] {
            assert!(!text.contains(credential), "{credential} shown in:\n{text}");
        }
    }
}

/// The artifact named `name`, once complete.
fn artifact(mock: &Mock, name: &str) -> Option<Artifact> {
    mock.state
        .lock()
        .unwrap()
        .artifacts
        .values()
        .find(|artifact| artifact.complete && artifact.request["name"] == name)
        .cloned()
}

fn directories_are_pushed_then_fetched() {
    let push = temp_file("run_artifacts", "push.mel", PUSH_SCRIPT);
    let fetch = temp_file("run_artifacts", "fetch.mel", FETCH_SCRIPT);
    let mock = api_server();
    let pushed = volume("pushed", &site());
    #[cfg(unix)]
    std::os::unix::fs::symlink("index.html", pushed.join("site/home.html")).unwrap();

    let output = run(&push, Some(&mock.address), &pushed, &["--name", "report"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{:?}", output);
    assert_contains(&stdout, "artifact: pushed");
    assert_contains(&stdout, r#""state":"complete""#);
    assert_no_credentials(&output);
    let report = artifact(&mock, "report").expect(&stdout);
    assert_eq!(
        report.request,
        json!({
            "name": "report",
            "entrypoint": "index.html",
            "access": "public",
            "retention": {"days": 30},
            "lock": false,
            "evidence": "test_report",
        })
    );
    // Links are left out.
    assert_eq!(
        report.files.keys().collect::<Vec<_>>(),
        ["assets/css/main.css", "assets/data.bin", "index.html"]
    );
    {
        let state = mock.state.lock().unwrap();
        assert_eq!(
            state.refused_parts.len(),
            1,
            "a part was refused once, then sent again"
        );
        assert!(state
            .requests
            .iter()
            .filter(|(target, _)| target.contains(" /storage/"))
            .all(|(_, authorization)| authorization.is_none()));
    }

    // Fetched back by another run of the organization, a download being cut once.
    let output = run(
        &fetch,
        Some(&mock.address),
        &pushed,
        &["--run", RUN_ID, "--name", "report"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{:?}", output);
    assert_contains(&stdout, "artifact: fetched");
    assert_no_credentials(&output);
    for (file, content) in site() {
        assert_eq!(
            std::fs::read(pushed.join("fetched").join(file)).unwrap(),
            content,
            "{file}"
        );
    }
    assert!(!pushed.join("fetched/home.html").exists());
    assert!(!mock.state.lock().unwrap().cut_downloads.is_empty());

    let _ = std::fs::remove_dir_all(&pushed);
}

fn files_are_pushed_alone() {
    let file = temp_file("run_artifacts", "file.mel", FILE_SCRIPT);
    let mock = api_server();
    let pushed = volume("alone", &[("bin/hexyl", b"\x7fELF binary".to_vec())]);

    let output = run(
        &file,
        Some(&mock.address),
        &pushed,
        &["--name", "binary", "--path", "site/bin/hexyl"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{:?}", output);
    assert_contains(&stdout, "artifact: pushed");
    let binary = artifact(&mock, "binary").expect(&stdout);
    assert_eq!(binary.request["retention"], json!("never"));
    assert_eq!(binary.request["entrypoint"], Value::Null);
    assert_eq!(binary.request["evidence"], Value::Null);
    assert_eq!(binary.files.keys().collect::<Vec<_>>(), ["hexyl"]);

    let _ = std::fs::remove_dir_all(&pushed);
}

fn tampered_files_are_removed() {
    let push = temp_file("run_artifacts", "push.mel", PUSH_SCRIPT);
    let fetch = temp_file("run_artifacts", "fetch.mel", FETCH_SCRIPT);
    let mock = api_server();
    let pushed = volume("tampered", &site());

    let output = run(&push, Some(&mock.address), &pushed, &["--name", "report"]);
    assert!(output.status.success(), "{:?}", output);
    // A file is altered in storage, its sha256 staying the one recorded.
    {
        let mut state = mock.state.lock().unwrap();
        let object = state
            .artifacts
            .values()
            .find(|artifact| artifact.complete)
            .unwrap()
            .files["index.html"]
            .object
            .clone();
        state.objects.get_mut(&object).unwrap()[0] ^= 0xff;
    }

    let output = run(
        &fetch,
        Some(&mock.address),
        &pushed,
        &["--run", RUN_ID, "--name", "report"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "artifact: not fetched");
    assert_contains(
        &stdout,
        "'index.html' is not the file api.melodium.tech recorded",
    );
    assert!(!pushed.join("fetched/index.html").exists());
    assert_no_credentials(&output);

    let _ = std::fs::remove_dir_all(&pushed);
}

/// The token of the run is masked from the start: a file holding it, or a path naming it, is
/// never uploaded whole, and the artifact never completes.
fn revealed_values_never_leave_in_artifacts() {
    let push = temp_file("run_artifacts", "push.mel", PUSH_SCRIPT);
    let mock = api_server();
    let content = volume(
        "leak_content",
        &[
            ("index.html", b"index".to_vec()),
            (
                "env",
                format!("MELODIUM_API_TOKEN={RUN_TOKEN}\n").into_bytes(),
            ),
        ],
    );

    let output = run(&push, Some(&mock.address), &content, &["--name", "leak"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "artifact: not pushed");
    assert_contains(
        &stdout,
        "the data holds a value revealed from secret 'api-run:token'",
    );
    assert!(artifact(&mock, "leak").is_none());
    assert_no_credentials(&output);

    let path = volume(
        "leak_path",
        &[(
            &format!("{RUN_TOKEN}.txt"),
            b"named after the token".to_vec(),
        )],
    );
    let output = run(&push, Some(&mock.address), &path, &["--name", "named"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "artifact: not pushed");
    assert_contains(
        &stdout,
        "the data holds a value revealed from secret 'api-run:token'",
    );
    assert!(artifact(&mock, "named").is_none());

    let _ = std::fs::remove_dir_all(&content);
    let _ = std::fs::remove_dir_all(&path);
}

fn missing_artifacts_fail_fetches() {
    let fetch = temp_file("run_artifacts", "fetch.mel", FETCH_SCRIPT);
    let mock = api_server();
    let empty = volume("missing", &[]);

    let output = run(
        &fetch,
        Some(&mock.address),
        &empty,
        &["--run", RUN_ID, "--name", "nothing"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "artifact: not fetched");
    assert_contains(
        &stdout,
        "api.melodium.tech answered 404 Not Found: {\"error\":\"The artifact does not exist\"}",
    );
    assert!(!empty.join("fetched").exists());

    let _ = std::fs::remove_dir_all(&empty);
}

fn artifacts_need_api_melodium_tech() {
    let push = temp_file("run_artifacts", "push.mel", PUSH_SCRIPT);
    let fetch = temp_file("run_artifacts", "fetch.mel", FETCH_SCRIPT);
    let local = volume("local", &site());

    for output in [
        run(&push, None, &local, &["--name", "report"]),
        run(&fetch, None, &local, &["--run", RUN_ID, "--name", "report"]),
    ] {
        assert_contains(
            &String::from_utf8_lossy(&output.stdout),
            "api.melodium.tech is only reached by the programs it runs",
        );
    }

    let _ = std::fs::remove_dir_all(&local);
}

#[cfg(unix)]
fn steps_push_artifacts_once_commands_succeed() {
    let step = temp_file("run_artifacts", "step.mel", STEP_SCRIPT);
    let mock = api_server();

    // A directory of the volume and a file of the local file system, pushed before the step
    // finishes.
    let succeeding = volume("step_success", &[]);
    let output = run(
        &step,
        Some(&mock.address),
        &succeeding,
        &["--directory", succeeding.to_str().unwrap(), "--exit", "0"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{:?}", output);
    assert_contains(&stdout, "step: finished");
    assert!(!stdout.contains("not pushed"), "{}", stdout);
    let report = artifact(&mock, "report").expect(&stdout);
    assert_eq!(
        report.files.keys().collect::<Vec<_>>(),
        ["index.html", "nested/data.txt"]
    );
    assert_eq!(report.request["evidence"], Value::Null);
    let binary = artifact(&mock, "binary").expect(&stdout);
    assert_eq!(binary.files.keys().collect::<Vec<_>>(), ["tool"]);
    assert_eq!(binary.request["evidence"], Value::Null);
    // Evidence is a file of its own, of the kind given.
    let tests = artifact(&mock, "tests").expect(&stdout);
    assert_eq!(tests.files.keys().collect::<Vec<_>>(), ["tests.xml"]);
    assert_eq!(tests.request["evidence"], json!("test_report"));
    assert_no_credentials(&output);

    // Failing commands push nothing.
    let failing = volume("step_failure", &[]);
    let output = run(
        &step,
        Some(&mock.address),
        &failing,
        &["--directory", failing.to_str().unwrap(), "--exit", "1"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "step: finished");
    assert!(!stdout.contains("step: success"), "{}", stdout);
    assert_eq!(mock.state.lock().unwrap().artifacts.len(), 3);

    // Outside api.melodium.tech, the step succeeds, only warning.
    let local = volume("step_local", &[]);
    let output = run(
        &step,
        None,
        &local,
        &["--directory", local.to_str().unwrap(), "--exit", "0"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "step: success");
    assert_contains(&stdout, "step: finished");
    assert_contains(
        &stdout,
        "Artifact `report` not pushed: api.melodium.tech is only reached by the programs it runs",
    );

    for volume in [succeeding, failing, local] {
        let _ = std::fs::remove_dir_all(&volume);
    }
}

/// SHA-256 of `content`, in lowercase hexadecimal.
fn sha256(content: &[u8]) -> String {
    let mut digest = Command::new("sha256sum")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    digest.stdin.take().unwrap().write_all(content).unwrap();
    let output = digest.wait_with_output().unwrap();
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

#[cfg(unix)]
fn files_are_pushed_as_evidence() {
    let evidence = temp_file("run_artifacts", "evidence.mel", EVIDENCE_SCRIPT);
    let mock = api_server();
    let sbom = br#"{"bomFormat": "CycloneDX", "specVersion": "1.6", "components": []}"#.to_vec();
    let pushed = volume("evidence", &[("sbom.cdx.json", sbom.clone())]);

    let output = run(
        &evidence,
        Some(&mock.address),
        &pushed,
        &[
            "--name",
            "tool-sbom",
            "--path",
            "site/sbom.cdx.json",
            "--kind",
            "sbom",
        ],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{:?}", output);
    assert_contains(&stdout, "evidence: pushed");
    let pushed_sbom = artifact(&mock, "tool-sbom").expect(&stdout);
    assert_eq!(pushed_sbom.request["evidence"], json!("sbom"));
    assert_eq!(pushed_sbom.request["lock"], json!(true));
    assert_eq!(pushed_sbom.request["access"], json!("public"));
    // The SHA-256 of the file is computed while uploading, and declared at completion.
    assert_eq!(pushed_sbom.files["sbom.cdx.json"].sha256, sha256(&sbom));
    assert_no_credentials(&output);

    // A kind api.melodium.tech does not know fails the push, with its reason.
    let output = run(
        &evidence,
        Some(&mock.address),
        &pushed,
        &[
            "--name",
            "tool-invoice",
            "--path",
            "site/sbom.cdx.json",
            "--kind",
            "invoice",
        ],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "evidence: not pushed");
    assert_contains(&stdout, "unknown evidence kind");
    assert!(artifact(&mock, "tool-invoice").is_none());

    let _ = std::fs::remove_dir_all(&pushed);
}

/// Content of the file `path` of the complete artifact `name`.
fn artifact_content(mock: &Mock, name: &str, path: &str) -> Vec<u8> {
    let pushed = artifact(mock, name).unwrap_or_else(|| panic!("no artifact {name}"));
    mock.state.lock().unwrap().objects[&pushed.files[path].object].clone()
}

/// An ordinary step makes the SBOM of what a program built, with Trivy, and pushes it as `sbom`
/// evidence. The runner is `melodium dist` on this machine, giving the volume `data` to its
/// local executor, which finds `trivy` in `PATH`.
#[cfg(unix)]
fn steps_push_sboms_they_make_as_evidence() {
    if Command::new("trivy").arg("--version").output().is_err() {
        println!("trivy is not installed, SBOMs not tested");
        return;
    }
    let script = temp_file("run_artifacts", "sbom.mel", SBOM_SCRIPT);
    let mock = api_server();
    let volume = volume(
        "sbom",
        &[("app/requirements.txt", b"Django==2.2.0\n".to_vec())],
    );
    // Empty, to see what Trivy keeps there.
    let cache = temp_path("run_artifacts", "sbom_cache");
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).unwrap();

    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
        .to_string();
    let runner_log = temp_path("run_artifacts", "sbom_runner.log");
    let group = "35435435-0354-0354-0354-354354354354";
    let (recv_key, send_key) = (
        "2f6e2a2e-6b4b-5a2e-9b3e-2f6a2e6b4b5a",
        "5a2e6b4b-2f6e-2a2e-9b3e-6b4b5a2e2f6a",
    );
    let mut runner = melodium()
        .args(["dist", "--localhost", "--port", &port, "--wait", "60"])
        .args(["--duration", "600"])
        .env("MELODIUM_GROUP_ID", group)
        .env("MELODIUM_DIST_RECV_KEY", recv_key)
        .env("MELODIUM_DIST_SEND_KEY", send_key)
        .env("MELODIUM_API_URL", &mock.address)
        .env("MELODIUM_API_TOKEN", RUN_TOKEN)
        .env("MELODIUM_RUN_ID", RUN_ID)
        .env("MELODIUM_RUN_VOLUMES", "data")
        .env("MELODIUM_RUN_VOLUME_data", &volume)
        .stdout(std::fs::File::create(&runner_log).unwrap())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    // Listening once it takes connections.
    let started = std::time::Instant::now();
    while TcpStream::connect(format!("127.0.0.1:{port}")).is_err() {
        assert!(started.elapsed().as_secs() < 30, "runner not listening");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let output = melodium()
        .arg(&script)
        .args(["--port", &port, "--name", "app-sbom"])
        .args(["--source", volume.join("site/app").to_str().unwrap()])
        .args(["--output", volume.join("sbom.cdx.json").to_str().unwrap()])
        .args(["--cache_dir", cache.to_str().unwrap()])
        .env("MELODIUM_GROUP_ID", group)
        .env("MELODIUM_SECRET_DIST_REMOTE_KEY", recv_key)
        .env("MELODIUM_SECRET_DIST_SELF_KEY", send_key)
        .env_remove("MELODIUM_API_URL")
        .env_remove("MELODIUM_API_TOKEN")
        .env_remove("MELODIUM_RUN_ID")
        .output()
        .unwrap();
    let _ = runner.kill();
    let _ = runner.wait();
    // What the runner logged too, such as artifacts not pushed.
    let stdout = format!(
        "{}\nrunner:\n{}",
        String::from_utf8_lossy(&output.stdout),
        std::fs::read_to_string(&runner_log).unwrap_or_default()
    );

    assert_contains(&stdout, "sbom: success");
    assert_contains(&stdout, "sbom: finished");
    assert!(!stdout.contains("not pushed"), "{}", stdout);
    let pushed = artifact(&mock, "app-sbom").expect(&stdout);
    assert_eq!(pushed.request["evidence"], json!("sbom"));
    assert_eq!(pushed.files.keys().collect::<Vec<_>>(), ["sbom.cdx.json"]);
    let sbom: Value =
        serde_json::from_slice(&artifact_content(&mock, "app-sbom", "sbom.cdx.json")).unwrap();
    assert_eq!(sbom["bomFormat"], json!("CycloneDX"), "{}", sbom);
    assert!(sbom["specVersion"].is_string(), "{}", sbom);
    assert!(
        sbom["components"]
            .as_array()
            .unwrap()
            .iter()
            .any(|component| component["name"] == "Django" && component["version"] == "2.2.0"),
        "{}",
        sbom
    );
    // `--format cyclonedx` scans for no vulnerability, so no database was downloaded.
    assert!(
        sbom["vulnerabilities"]
            .as_array()
            .map_or(true, |vulnerabilities| vulnerabilities.is_empty()),
        "{}",
        sbom
    );
    assert!(!cache.join("db").exists());

    let _ = std::fs::remove_dir_all(&volume);
    let _ = std::fs::remove_dir_all(&cache);
}

/// Report of one medium finding, and a critical one excluded by VEX.
fn report() -> Value {
    json!({
        "bomFormat": "CycloneDX",
        "metadata": {"properties": [{"name": "cadence:unchecked_components", "value": "3"}]},
        "components": [{"bom-ref": "component-1", "name": "Django", "version": "2.2.0"}],
        "vulnerabilities": [
            {
                "id": "CVE-2026-1111",
                "ratings": [{"severity": "medium"}],
                "affects": [{"ref": "component-1"}],
                "properties": [{"name": "cadence:fixed_version", "value": "2.2.1"}]
            },
            {
                "id": "CVE-2026-2222",
                "ratings": [{"severity": "critical"}],
                "affects": [{"ref": "component-1"}],
                "analysis": {"state": "not_affected", "justification": "code_not_reachable"}
            }
        ]
    })
}

/// Runs the gate on a runner, the mock answering 503 `unavailable.0` times, asking to wait
/// `unavailable.1` seconds, and gives what was shown and what was asked.
fn gate(
    case: &str,
    fail_on: &str,
    on_unavailable: &str,
    unavailable: (usize, u32),
) -> (String, Vec<Value>) {
    let script = temp_file(
        "run_artifacts",
        &format!("gate_{case}.mel"),
        &GATE_SCRIPT
            .replace("|FAIL_ON()", &format!("|{fail_on}()"))
            .replace("|ON_UNAVAILABLE()", &format!("|{on_unavailable}()")),
    );
    let mock = api_server();
    mock.state.lock().unwrap().unavailable = unavailable;
    let volume = volume(&format!("gate_{case}"), &[]);
    std::fs::write(volume.join("sbom.cdx.json"), r#"{"bomFormat":"CycloneDX"}"#).unwrap();
    std::fs::write(volume.join("vex.json"), r#"{"statements":[]}"#).unwrap();

    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
        .to_string();
    let runner_log = temp_path("run_artifacts", &format!("gate_{case}_runner.log"));
    let group = "35435435-0354-0354-0354-354354354354";
    let (recv_key, send_key) = (
        "2f6e2a2e-6b4b-5a2e-9b3e-2f6a2e6b4b5a",
        "5a2e6b4b-2f6e-2a2e-9b3e-6b4b5a2e2f6a",
    );
    let mut runner = melodium()
        .args(["dist", "--localhost", "--port", &port, "--wait", "60"])
        .args(["--duration", "300"])
        .env("MELODIUM_GROUP_ID", group)
        .env("MELODIUM_DIST_RECV_KEY", recv_key)
        .env("MELODIUM_DIST_SEND_KEY", send_key)
        .env("MELODIUM_API_URL", &mock.address)
        .env("MELODIUM_API_TOKEN", RUN_TOKEN)
        .env("MELODIUM_RUN_ID", RUN_ID)
        .env("MELODIUM_RUN_VOLUMES", "data")
        .env("MELODIUM_RUN_VOLUME_data", &volume)
        .stdout(std::fs::File::create(&runner_log).unwrap())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let started = std::time::Instant::now();
    while TcpStream::connect(format!("127.0.0.1:{port}")).is_err() {
        assert!(started.elapsed().as_secs() < 30, "runner not listening");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let output = melodium()
        .arg(&script)
        .args(["--port", &port])
        .env("MELODIUM_GROUP_ID", group)
        .env("MELODIUM_SECRET_DIST_REMOTE_KEY", recv_key)
        .env("MELODIUM_SECRET_DIST_SELF_KEY", send_key)
        .env_remove("MELODIUM_API_URL")
        .env_remove("MELODIUM_API_TOKEN")
        .env_remove("MELODIUM_RUN_ID")
        .output()
        .unwrap();
    let _ = runner.kill();
    let _ = runner.wait();
    let shown = format!(
        "{}{}\nrunner:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
        std::fs::read_to_string(&runner_log).unwrap_or_default()
    );
    let matches = mock.state.lock().unwrap().matches.clone();
    let _ = std::fs::remove_dir_all(&volume);
    (shown, matches)
}

fn gates_show_findings_after_retrying() {
    let (shown, matches) = gate("passing", "high", "fail", (1, 1));
    assert_contains(
        &shown,
        "Vulnerabilities: 1 found, 1 suppressed, 3 components not checked",
    );
    assert_contains(&shown, "CVE-2026-1111");
    assert_contains(&shown, "not_affected, code_not_reachable");
    assert_contains(&shown, "gate: passed");
    assert_contains(&shown, "gate: finished");
    assert!(!shown.contains("gate: failed"), "{}", shown);
    // Below the severity failed on.
    assert!(!shown.contains("gate: vulnerable"), "{}", shown);
    let asked = json!({
        "artifact": "app-sbom",
        "path": "sbom.cdx.json",
        "vex": [{"artifact": "app-vex", "path": "vex.json"}]
    });
    assert_eq!(matches, [asked.clone(), asked], "{}", shown);
}

fn gates_fail_from_their_severity() {
    let (shown, _) = gate("failing", "medium", "fail", (0, 0));
    assert_contains(&shown, "gate: vulnerable");
    assert_contains(&shown, "gate: failed");
    assert_contains(&shown, "gate: finished");
    assert_contains(&shown, "1 vulnerabilities of severity medium or above");
    assert!(!shown.contains("gate: passed"), "{}", shown);
}

fn gates_without_report_warn_or_fail() {
    // Asked to wait longer than the gate does: no other attempt.
    let (shown, matches) = gate("warning", "high", "warn", (1, 600));
    assert_contains(&shown, "Vulnerabilities not checked");
    assert_contains(&shown, "gate: passed");
    assert_contains(&shown, "gate: finished");
    assert_eq!(matches.len(), 1, "{}", shown);

    let (shown, _) = gate("unavailable", "high", "fail", (1, 600));
    assert_contains(&shown, "Vulnerabilities not checked");
    assert_contains(&shown, "gate: failed");
    assert!(!shown.contains("gate: passed"), "{}", shown);
}

pub fn run_cases() -> ! {
    let mut cases: Vec<(&str, fn())> = Vec::new();
    cases.push((
        "directories_are_pushed_then_fetched",
        directories_are_pushed_then_fetched,
    ));
    cases.push(("files_are_pushed_alone", files_are_pushed_alone));
    // Digests are checked with `sha256sum`.
    #[cfg(unix)]
    cases.push(("files_are_pushed_as_evidence", files_are_pushed_as_evidence));
    cases.push(("tampered_files_are_removed", tampered_files_are_removed));
    cases.push((
        "revealed_values_never_leave_in_artifacts",
        revealed_values_never_leave_in_artifacts,
    ));
    cases.push((
        "missing_artifacts_fail_fetches",
        missing_artifacts_fail_fetches,
    ));
    cases.push((
        "artifacts_need_api_melodium_tech",
        artifacts_need_api_melodium_tech,
    ));
    // The step runs `sh`.
    #[cfg(unix)]
    cases.push((
        "steps_push_artifacts_once_commands_succeed",
        steps_push_artifacts_once_commands_succeed,
    ));
    // The runner runs `trivy` on its local executor.
    #[cfg(unix)]
    cases.push((
        "steps_push_sboms_they_make_as_evidence",
        steps_push_sboms_they_make_as_evidence,
    ));
    // The step pushing the evidence runs `true`.
    #[cfg(unix)]
    cases.extend([
        (
            "gates_show_findings_after_retrying",
            gates_show_findings_after_retrying as fn(),
        ),
        (
            "gates_fail_from_their_severity",
            gates_fail_from_their_severity,
        ),
        (
            "gates_without_report_warn_or_fail",
            gates_without_report_warn_or_fail,
        ),
    ]);
    tester::cases(&cases)
}

fn main() {
    run_cases();
}
