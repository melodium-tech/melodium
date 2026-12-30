//! `melodium dist` takes its keys from files or the environment, and refuses plain TCP
//! on addresses other than loopback ones unless explicitly allowed.

use std::path::PathBuf;
use std::process::{Command, Output};

fn key_file(name: &str, content: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("melodium_dist_keys_{}_{name}", std::process::id()));
    std::fs::write(&path, content).unwrap();
    path
}

fn dist(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new("melodium");
    command
        .arg("dist")
        .args(["--port", "0", "--wait", "1"])
        .args(args)
        .env_remove("MELODIUM_DIST_RECV_KEY")
        .env_remove("MELODIUM_DIST_SEND_KEY");
    for (name, value) in env {
        command.env(name, value);
    }
    command.output().unwrap()
}

const RECV_KEY: &str = "4b1f6c8e-7d2a-4f0e-9c3b-1a2b3c4d5e6f";
const SEND_KEY: &str = "9e8d7c6b-5a4f-4e3d-8c2b-1a0f9e8d7c6b";

/// The `dist` runs of this tester all end on their `--wait` timeout, which is not a
/// run: the worker exits with an error saying no distribution was launched. Keys are
/// then checked by what the error does *not* say.
fn assert_wait_timeout_without_key_error(output: &Output) {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no distribution was launched"), "{stderr}");
    assert!(!stderr.contains("is not a valid key"), "{stderr}");
    assert!(!stderr.contains("no key given"), "{stderr}");
}

fn keys_come_from_files_or_environment() {
    let recv = key_file("recv", &format!("{RECV_KEY}\n"));
    let send = key_file("send", SEND_KEY);

    let output = dist(
        &[
            "--localhost",
            "--recv-key-file",
            recv.to_str().unwrap(),
            "--send-key-file",
            send.to_str().unwrap(),
        ],
        &[],
    );
    assert_wait_timeout_without_key_error(&output);

    let output = dist(
        &["--localhost"],
        &[
            ("MELODIUM_DIST_RECV_KEY", RECV_KEY),
            ("MELODIUM_DIST_SEND_KEY", SEND_KEY),
        ],
    );
    assert_wait_timeout_without_key_error(&output);
}

fn key_errors_are_explicit() {
    let recv = key_file("errors_recv", RECV_KEY);
    let invalid = key_file("invalid", "invalid-key-sentinel");

    let missing = dist(&["--localhost"], &[]);
    assert_eq!(missing.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&missing.stderr);
    assert!(stderr.contains("no key given, use --recv-key-file or MELODIUM_DIST_RECV_KEY"));
    assert!(stderr.contains("no key given, use --send-key-file or MELODIUM_DIST_SEND_KEY"));

    let invalid = dist(
        &[
            "--localhost",
            "--recv-key-file",
            invalid.to_str().unwrap(),
            "--send-key",
            SEND_KEY,
        ],
        &[],
    );
    assert_eq!(invalid.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&invalid.stderr);
    assert!(stderr.contains("is not a valid key"), "{}", stderr);
    assert!(!stderr.contains("invalid-key-sentinel"), "{}", stderr);

    let both = dist(
        &[
            "--localhost",
            "--recv-key",
            RECV_KEY,
            "--recv-key-file",
            recv.to_str().unwrap(),
            "--send-key",
            SEND_KEY,
        ],
        &[],
    );
    assert_eq!(both.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&both.stderr)
        .contains("--recv-key and --recv-key-file cannot be given together"));
}

fn keys_as_arguments_are_deprecated() {
    let output = dist(
        &[
            "--localhost",
            "--recv-key",
            RECV_KEY,
            "--send-key",
            SEND_KEY,
        ],
        &[],
    );
    assert_wait_timeout_without_key_error(&output);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("prefer --recv-key-file or MELODIUM_DIST_RECV_KEY"));
    assert!(stderr.contains("prefer --send-key-file or MELODIUM_DIST_SEND_KEY"));
}

fn plain_tcp_is_refused_on_other_than_loopback_unless_allowed() {
    let keys = [
        ("MELODIUM_DIST_RECV_KEY", RECV_KEY),
        ("MELODIUM_DIST_SEND_KEY", SEND_KEY),
    ];

    let refused = dist(&["--ip", "0.0.0.0", "--disable-tls"], &keys);
    assert_eq!(refused.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&refused.stderr).contains(
        "TLS cannot be disabled on 0.0.0.0, as it is not a loopback address, unless --allow-plain-tcp is given"
    ));

    for args in [
        &["--ip", "0.0.0.0", "--disable-tls", "--allow-plain-tcp"][..],
        &["--localhost", "--disable-tls"][..],
    ] {
        let allowed = dist(args, &keys);
        assert_wait_timeout_without_key_error(&allowed);
        let stderr = String::from_utf8_lossy(&allowed.stderr);
        assert!(stderr.contains("TLS is disabled"), "{stderr}");
    }
}

pub fn run_cases() -> ! {
    let mut cases: Vec<(&str, fn())> = Vec::new();
    cases.push((
        "keys_come_from_files_or_environment",
        keys_come_from_files_or_environment,
    ));
    cases.push(("key_errors_are_explicit", key_errors_are_explicit));
    cases.push((
        "keys_as_arguments_are_deprecated",
        keys_as_arguments_are_deprecated,
    ));
    cases.push((
        "plain_tcp_is_refused_on_other_than_loopback_unless_allowed",
        plain_tcp_is_refused_on_other_than_loopback_unless_allowed,
    ));
    tester::cases(&cases)
}

fn main() {
    run_cases();
}
