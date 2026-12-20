//! A run reporting anything to the API tells it once what it runs, its entrypoint and
//! parameters, whether or not the API takes a program dump.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use tester::{melodium, temp_file};

const SCRIPT: &str = include_str!("../../../report_program.mel");
const RUN_ID: &str = "7b0c6c1e-3f0a-4a57-9b7e-0d6a1f2b3c4d";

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

    // No upload is asked for: neither logs, debug, nor program dump.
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
    let script = temp_file("report_program", "report_program.mel", SCRIPT);
    let (api_url, requests) = api_server();
    let output = melodium()
        .args(["run", "--api-report"])
        .args(options)
        .arg(&script)
        .args(["--greeting", "hello"])
        .env("MELODIUM_API_URL", &api_url)
        .env("MELODIUM_API_TOKEN", "t0ken-sentinel")
        .env("MELODIUM_RUN_ID", RUN_ID)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    let requests = requests.lock().unwrap();
    requests.clone()
}

/// The details posted, expected to be so exactly once.
fn details(requests: &[(String, String)]) -> serde_json::Value {
    let target = format!("POST /execution/report/run/{RUN_ID}/program/details");
    let posted: Vec<_> = requests.iter().filter(|(t, _)| *t == target).collect();
    assert_eq!(posted.len(), 1, "{:?}", requests);
    serde_json::from_str(&posted[0].1).unwrap()
}

fn status_only_runs_tell_what_they_run() {
    let requests = run(&["--api-report-disable-logs"]);
    let details = details(&requests);
    assert_eq!(details["run_id"], RUN_ID);
    assert_eq!(details["entrypoint"]["name"], "main", "{details}");
    assert!(details["parameters"]["greeting"]
        .to_string()
        .contains("hello"));
    assert!(!requests
        .iter()
        .any(|(t, _)| t == "POST /execution/report/request"));
}

fn runs_without_program_dump_tell_what_they_run() {
    details(&run(&[]));
    details(&run(&["--api-report-disable-status"]));
}

fn runs_reporting_nothing_tell_nothing() {
    let requests = run(&["--api-report-disable-status", "--api-report-disable-logs"]);
    assert!(requests.is_empty(), "{:?}", requests);
}

fn main() {
    tester::cases(&[
        (
            "status_only_runs_tell_what_they_run",
            status_only_runs_tell_what_they_run,
        ),
        (
            "runs_without_program_dump_tell_what_they_run",
            runs_without_program_dump_tell_what_they_run,
        ),
        (
            "runs_reporting_nothing_tell_nothing",
            runs_reporting_nothing_tell_nothing,
        ),
    ])
}
