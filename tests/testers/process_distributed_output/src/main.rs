//! A `melodium dist` node runs a command through its local executor, and its output and exit
//! code come back to the engine that asked for the distribution.
//!
//! The node listens with TLS on localhost, its keys given by `MELODIUM_DIST_RECV_KEY` and
//! `MELODIUM_DIST_SEND_KEY`. On Windows the command is run by `cmd`, elsewhere by `sh`.

use std::process::{exit, Child, Command, ExitStatus};
use std::thread::sleep;
use std::time::{Duration, Instant};

const DIST_PORT: &str = "28064";
const RECV_KEY: &str = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";
const SEND_KEY: &str = "9b8a7f6e-5d4c-4b3a-8f9e-0d1c2b3a4f5e";
const GROUP_ID: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const RUN_TIMEOUT: Duration = Duration::from_secs(60);

const EXPECTED_OUTPUT: &str = "Pingouin";
const EXPECTED_EXIT: &str = "3";

/// Command printing `EXPECTED_OUTPUT` and exiting with `EXPECTED_EXIT`, as Mélodium literals
/// of its program and arguments.
fn command() -> (&'static str, &'static str) {
    if cfg!(windows) {
        (r#""cmd""#, r#"["/c", "echo Pingouin& exit 3"]"#)
    } else {
        (r#""sh""#, r#"["-c", "echo Pingouin; exit 3"]"#)
    }
}

fn main() {
    for file in ["output.log", "errors.log", "exit.log", "failure.log"] {
        let _ = std::fs::remove_file(file);
    }

    let mut node = Command::new("melodium")
        .env("MELODIUM_GROUP_ID", GROUP_ID)
        .env("MELODIUM_DIST_RECV_KEY", RECV_KEY)
        .env("MELODIUM_DIST_SEND_KEY", SEND_KEY)
        .args(["dist", "--localhost", "--port", DIST_PORT])
        .args(["--wait", "30", "--duration", "30"])
        .spawn()
        .expect("failed to launch Mélodium executable");

    sleep(Duration::from_millis(500));

    let (program, arguments) = command();
    let mut melodium = Command::new("melodium")
        .env("MELODIUM_GROUP_ID", GROUP_ID)
        .env("MELODIUM_SECRET_DIST_REMOTE_KEY", RECV_KEY)
        .env("MELODIUM_SECRET_DIST_SELF_KEY", SEND_KEY)
        .args(["run", "--parse-arguments", "process_distributed_output.mel"])
        .args(["--distrib_port", DIST_PORT])
        .args(["--program", program])
        .args(["--arguments", arguments])
        .spawn()
        .expect("failed to launch Mélodium executable");

    let run_status = wait_with_timeout(&mut melodium, RUN_TIMEOUT);
    let node_status = wait_with_timeout(&mut node, RUN_TIMEOUT);

    let _ = melodium.kill();
    let _ = node.kill();

    for file in ["failure.log", "output.log", "errors.log", "exit.log"] {
        eprintln!(
            "{file}: {}",
            std::fs::read_to_string(file).unwrap_or("Rien".to_string())
        );
    }

    let mut failed = false;
    if !succeeded("melodium run", run_status) {
        failed = true;
    }
    if !succeeded("melodium dist", node_status) {
        failed = true;
    }

    let output = std::fs::read_to_string("output.log").unwrap_or_default();
    if output.trim_end() != EXPECTED_OUTPUT {
        eprintln!("Failure, expected output {EXPECTED_OUTPUT:?}, got {output:?}");
        failed = true;
    }

    let exit_code = std::fs::read_to_string("exit.log").unwrap_or_default();
    if exit_code != EXPECTED_EXIT {
        eprintln!("Failure, expected exit code {EXPECTED_EXIT}, got {exit_code:?}");
        failed = true;
    }

    if failed {
        exit(1);
    }
    eprintln!("process_distributed_output passed");
}

fn succeeded(name: &str, status: Option<ExitStatus>) -> bool {
    match status {
        Some(status) if status.success() => true,
        Some(status) => {
            eprintln!("Failure, {name} exited with status {status}");
            false
        }
        None => {
            eprintln!("Failure, {name} did not exit on its own in time");
            false
        }
    }
}

/// Polls `child` for its exit, without killing it, up to `timeout`.
fn wait_with_timeout(child: &mut Child, timeout: Duration) -> Option<ExitStatus> {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    return None;
                }
                sleep(Duration::from_millis(200));
            }
            Err(_) => return None,
        }
    }
}
