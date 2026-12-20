//! The client against a local stand-in for the API, which records what it receives.

use melodium_api_client::{Api, ApiError, HttpClient};
use melodium_api_types::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    authorization: Option<String>,
    body: Vec<u8>,
}

/// Answers every request with `status` and `body`, and gives the address and what was received.
fn stand_in(status: u16, content_type: &str, body: &str) -> (String, Arc<Mutex<Vec<Seen>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (record, content_type, body) = (seen.clone(), content_type.to_string(), body.to_string());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut raw = Vec::new();
            let mut chunk = [0u8; 4096];
            let (head_end, length) = loop {
                let read = stream.read(&mut chunk).unwrap();
                raw.extend_from_slice(&chunk[..read]);
                if let Some(end) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&raw[..end]).to_lowercase();
                    let length = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length: "))
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    break (end + 4, length);
                }
            };
            while raw.len() < head_end + length {
                let read = stream.read(&mut chunk).unwrap();
                raw.extend_from_slice(&chunk[..read]);
            }
            let head = String::from_utf8_lossy(&raw[..head_end]).to_string();
            let mut lines = head.lines();
            let mut first = lines.next().unwrap().split(' ');
            let (method, path) = (first.next().unwrap(), first.next().unwrap());
            let authorization = lines.find_map(|l| {
                l.to_lowercase()
                    .starts_with("authorization: ")
                    .then(|| l["authorization: ".len()..].to_string())
            });
            record.lock().unwrap().push(Seen {
                method: method.to_string(),
                path: path.to_string(),
                authorization,
                body: raw[head_end..head_end + length].to_vec(),
            });
            let answer = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(answer.as_bytes()).unwrap();
        }
    });
    (address, seen)
}

fn client(address: &str) -> Api {
    Api::new(HttpClient::new(), address)
}

const OK: &str = r#"{"success":true}"#;

#[tokio::test]
async fn a_call_sends_the_token_and_the_json_body() {
    let (address, seen) = stand_in(200, "application/json", OK);
    let api = client(&address);
    api.set_token("cad_r_token").await.unwrap();
    let run = Uuid::new_v4();

    let answer = api
        .execution_report_update_run_logs_chunks(&run, &ExecutionReportingChunks { chunks: 3 })
        .await
        .unwrap();

    assert!(answer.success);
    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].method, "POST");
    assert_eq!(
        seen[0].path,
        format!("/execution/report/run/{run}/logs/chunks")
    );
    assert_eq!(seen[0].authorization.as_deref(), Some("Bearer cad_r_token"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&seen[0].body).unwrap(),
        serde_json::json!({"chunks": 3})
    );
}

#[tokio::test]
async fn a_call_that_needs_a_token_does_not_leave_without_one() {
    let (address, seen) = stand_in(200, "application/json", OK);
    let api = client(&address);

    let error = api.run_secret(&Uuid::new_v4(), "name").await.unwrap_err();

    assert!(matches!(error, ApiError::NotAuthenticated));
    assert!(seen.lock().unwrap().is_empty());

    api.set_token("t").await.unwrap();
    api.unset_token().await.unwrap();
    assert!(matches!(
        api.run_secret(&Uuid::new_v4(), "name").await,
        Err(ApiError::NotAuthenticated)
    ));
}

#[tokio::test]
async fn a_refusal_gives_its_status_and_what_the_api_said() {
    let (address, _) = stand_in(403, "text/plain", "The run has ended.\n");
    let api = client(&address);
    api.set_token("t").await.unwrap();

    let error = api
        .execution_report_update_run_debug_chunks(
            &Uuid::new_v4(),
            &ExecutionReportingChunks { chunks: 1 },
        )
        .await
        .unwrap_err();

    match error {
        ApiError::HttpError { status, body } => {
            assert_eq!(status.as_u16(), 403);
            assert_eq!(body.as_deref(), Some("The run has ended."));
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_secret_comes_as_bytes_at_its_slashed_path() {
    let (address, seen) = stand_in(200, "application/octet-stream", "p@ss word");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let run = Uuid::new_v4();

    let value = api.run_secret(&run, "registry/example").await.unwrap();

    assert_eq!(value, b"p@ss word");
    assert_eq!(
        seen.lock().unwrap()[0].path,
        format!("/execution/run/{run}/secret/registry/example")
    );
}

#[tokio::test]
async fn a_secret_is_written_as_raw_bytes() {
    let info = serde_json::json!({
        "version": 2, "created_date": "2026-12-20T10:00:00Z",
        "created_by_user_id": null, "created_by_run_id": null
    })
    .to_string();
    let (address, seen) = stand_in(200, "application/json", &info);
    let api = client(&address);
    api.set_token("t").await.unwrap();

    let version = api
        .run_store_secret(&Uuid::new_v4(), "token", vec![0, 255, 10])
        .await
        .unwrap();

    assert_eq!(version.version, 2);
    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].method, "PUT");
    assert_eq!(seen[0].body, vec![0, 255, 10]);
}

#[tokio::test]
async fn an_identity_token_is_asked_for_an_audience() {
    let answer =
        serde_json::json!({"value": "jwt", "expires_at": "2026-12-20T10:10:00Z"}).to_string();
    let (address, seen) = stand_in(200, "application/json", &answer);
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let run = Uuid::new_v4();

    let token = api.run_id_token(&run, "sts.amazonaws.com").await.unwrap();

    assert_eq!(token.value, "jwt");
    assert_eq!(
        seen.lock().unwrap()[0].path,
        format!("/execution/run/{run}/id-token?audience=sts.amazonaws.com")
    );
}

#[tokio::test]
async fn the_sbom_answer_is_given_as_written_and_a_refusal_says_why() {
    let request = VulnerabilityMatchRequest {
        artifact: "sbom".to_string(),
        path: "bom.json".to_string(),
        vex: Vec::new(),
    };
    let document = r#"{"bomFormat":"CycloneDX","vulnerabilities":[]}"#;
    let (address, _) = stand_in(200, "application/vnd.cyclonedx+json", document);
    let api = client(&address);
    api.set_token("t").await.unwrap();
    assert_eq!(
        api.run_vulnerabilities(&Uuid::new_v4(), &request)
            .await
            .unwrap(),
        document
    );

    let (address, _) = stand_in(503, "text/plain", "Advisories are not loaded yet.");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    match api.run_vulnerabilities(&Uuid::new_v4(), &request).await {
        Err(ApiError::HttpError { status, body }) => {
            assert_eq!(status.as_u16(), 503);
            assert_eq!(body.as_deref(), Some("Advisories are not loaded yet."));
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn an_artifact_manifest_is_read_with_or_without_a_token() {
    let artifact = serde_json::json!({"files": []}).to_string();
    // Not a valid manifest: only the request matters, the answer is refused as it is read.
    let (address, seen) = stand_in(200, "application/json", &artifact);
    let api = client(&address);
    let run = Uuid::new_v4();

    let _ = api.artifact_manifest(&run, "hexyl").await;
    api.set_token("t").await.unwrap();
    let _ = api.artifact_manifest(&run, "hexyl").await;

    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].path, format!("/artifacts/{run}/hexyl?manifest"));
    assert_eq!(seen[0].authorization, None);
    assert_eq!(seen[1].authorization.as_deref(), Some("Bearer t"));
}

#[tokio::test]
async fn the_access_of_a_run_is_nothing_until_the_machine_is_ready() {
    let (address, _) = stand_in(202, "text/plain", "Retry request later.");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    assert!(api
        .execution_run_access(&Uuid::new_v4())
        .await
        .unwrap()
        .is_none());

    let (address, _) = stand_in(200, "application/json", r#"{"error":["no machine"]}"#);
    let api = client(&address);
    api.set_token("t").await.unwrap();
    match api.execution_run_access(&Uuid::new_v4()).await.unwrap() {
        Some(ExecutionRunDistributionResponse::Error(errors)) => {
            assert_eq!(errors, vec!["no machine".to_string()])
        }
        other => panic!("{other:?}"),
    }
}
