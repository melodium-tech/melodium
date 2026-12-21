//! Runs reporting to the API also report the usage of their machine, on Linux, before their
//! end is told, unless asked not to.

use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use tester::{melodium, temp_file};

const SCRIPT: &str = include_str!("../../../usage_metrics.mel");
const RUN_ID: &str = "18818818-0188-0188-0188-188188188188";

/// Request received by the mock of the API: method and path, and body.
type Requests = Arc<Mutex<Vec<(String, String)>>>;

/// Reads one request, records it, and answers it.
fn answer(mut stream: TcpStream, requests: &Requests) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut length = 0;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        if header.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let body = String::from_utf8_lossy(&body).into_owned();

    let mut parts = request_line.split_whitespace();
    let target = format!(
        "{} {}",
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default()
    );

    // No upload is asked for.
    let response = if target == "POST /execution/report/request" {
        format!(
            r#"{},"dashboard":null,"logs":null,"debug":null,"program":null}}"#,
            body.trim().trim_end_matches('}')
        )
    } else if target == "POST /execution/run/start" {
        format!(r#"{{"ok":"{RUN_ID}"}}"#)
    } else {
        r#"{"success":true}"#.to_string()
    };

    requests.lock().unwrap().push((target, body));

    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
        response.len()
    )
}

fn api_server() -> (String, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let api_url = format!("http://{}", listener.local_addr().unwrap());
    let requests = Requests::default();
    let received = requests.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let requests = received.clone();
            std::thread::spawn(move || answer(stream, &requests));
        }
    });
    (api_url, requests)
}

/// Runs the program with `--api-report` and `options`, giving what the API received.
fn run(options: &[&str]) -> Vec<(String, String)> {
    let script = temp_file("usage_metrics", "usage_metrics.mel", SCRIPT);
    let (api_url, requests) = api_server();
    let output = melodium()
        .args(["run", "--api-report"])
        .args(options)
        .arg(&script)
        .env("MELODIUM_API_URL", &api_url)
        .env("MELODIUM_API_TOKEN", "t0ken-sentinel")
        .env("MELODIUM_RUN_ID", RUN_ID)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    let requests = requests.lock().unwrap();
    requests.clone()
}

fn metrics_target() -> String {
    format!("POST /execution/report/run/{RUN_ID}/metrics")
}

fn short_runs_report_their_usage_before_ending() {
    let requests = run(&[]);
    let targets: Vec<&str> = requests.iter().map(|(t, _)| t.as_str()).collect();
    let metrics = targets
        .iter()
        .position(|t| *t == metrics_target())
        .unwrap_or_else(|| panic!("{targets:?}"));
    let ended = targets
        .iter()
        .position(|t| *t == "POST /execution/run/ended")
        .unwrap_or_else(|| panic!("{targets:?}"));
    assert!(metrics < ended, "{targets:?}");

    let report: Value = serde_json::from_str(&requests[metrics].1).unwrap();
    assert_eq!(report["run_id"], RUN_ID);
    assert!(report["group_id"].is_string(), "{report}");
    assert!(
        report["scope"] == "host" || report["scope"] == "cgroup",
        "{report}"
    );
    assert!(report["capacity"]["mcpu"].as_u64().unwrap() > 0, "{report}");
    let samples = report["samples"].as_array().unwrap();
    assert_eq!(samples.len(), 1, "{report}");
    assert!(samples[0]["date"].is_string(), "{report}");
    assert!(samples[0]["memory_mb"].as_u64().unwrap() > 0, "{report}");
}

fn runs_reporting_only_logs_or_status_report_their_usage() {
    for option in ["--api-report-disable-status", "--api-report-disable-logs"] {
        let requests = run(&[option]);
        assert!(
            requests.iter().any(|(t, _)| *t == metrics_target()),
            "{option}: {requests:?}"
        );
    }
}

fn usage_is_not_reported_when_disabled() {
    let requests = run(&["--api-report-disable-metrics"]);
    assert!(
        !requests.iter().any(|(t, _)| *t == metrics_target()),
        "{requests:?}"
    );
}

fn main() {
    // Only Linux is measured.
    if !cfg!(target_os = "linux") {
        tester::skip("usage is only measured on Linux");
    }
    tester::cases(&[
        (
            "short_runs_report_their_usage_before_ending",
            short_runs_report_their_usage_before_ending,
        ),
        (
            "runs_reporting_only_logs_or_status_report_their_usage",
            runs_reporting_only_logs_or_status_report_their_usage,
        ),
        (
            "usage_is_not_reported_when_disabled",
            usage_is_not_reported_when_disabled,
        ),
    ])
}
