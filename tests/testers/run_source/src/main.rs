//! Programs declare the source they build from in the requests of their workers, with the
//! `program` origin, and parts left empty are not sent.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;
use tester::{melodium, temp_file};

const SCRIPT: &str = include_str!("../../../run_source.mel");

/// Starts a mock of the API answering the first request with an error, giving its address
/// and the body of the request it received.
fn api_server() -> (String, std::thread::JoinHandle<serde_json::Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let api_url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut request = Vec::new();
        let mut buffer = [0; 4096];
        while let Ok(n) = stream.read(&mut buffer) {
            if n == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..n]);
            let text = String::from_utf8_lossy(&request);
            if let Some((head, body)) = text.split_once("\r\n\r\n") {
                let length = head
                    .lines()
                    .find_map(|line| {
                        line.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|length| length.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if body.len() >= length {
                    break;
                }
            }
        }
        let _ =
            stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n");
        let request = String::from_utf8_lossy(&request).into_owned();
        let (head, body) = request.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("POST /execution/run/start "), "{}", head);
        serde_json::from_str(body).unwrap()
    });
    (api_url, server)
}

fn runners_declare_the_source_of_their_run() {
    let script = temp_file("run_source", "run_source.mel", SCRIPT);
    let (api_url, server) = api_server();
    let output = melodium()
        .arg(&script)
        .args(["--api_url", &api_url])
        .args(["--repository", "https://gitlab.com/group/project.git"])
        .args(["--revision", "1f316f6c4e"])
        .args(["--reference", "refs/heads/main"])
        .env("MELODIUM_SECRET_SOURCE_TEST_API_TOKEN", "t0ken-sentinel")
        .env_remove("MELODIUM_API_URL")
        .env_remove("MELODIUM_API_TOKEN")
        .env_remove("MELODIUM_RUN_ID")
        .output()
        .unwrap();
    let request = server.join().unwrap();
    assert_eq!(
        request["source"],
        serde_json::json!({
            "repository": "https://gitlab.com/group/project.git",
            "revision": "1f316f6c4e",
            "reference": "refs/heads/main",
            "origin": "program"
        }),
        "{:?}",
        output
    );
}

fn empty_parts_of_the_source_are_not_sent() {
    let script = temp_file("run_source", "run_source.mel", SCRIPT);
    let (api_url, server) = api_server();
    let output = melodium()
        .arg(&script)
        .args(["--api_url", &api_url])
        .args(["--repository", "https://gitlab.com/group/project.git"])
        .args(["--revision", "1f316f6c4e"])
        .env("MELODIUM_SECRET_SOURCE_TEST_API_TOKEN", "t0ken-sentinel")
        .env_remove("MELODIUM_API_URL")
        .env_remove("MELODIUM_API_TOKEN")
        .env_remove("MELODIUM_RUN_ID")
        .output()
        .unwrap();
    let request = server.join().unwrap();
    assert_eq!(
        request["source"],
        serde_json::json!({
            "repository": "https://gitlab.com/group/project.git",
            "revision": "1f316f6c4e",
            "origin": "program"
        }),
        "{:?}",
        output
    );
}

fn main() {
    tester::cases(&[
        (
            "runners_declare_the_source_of_their_run",
            runners_declare_the_source_of_their_run,
        ),
        (
            "empty_parts_of_the_source_are_not_sent",
            empty_parts_of_the_source_are_not_sent,
        ),
    ])
}
