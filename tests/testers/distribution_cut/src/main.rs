//! A distant engine ends while a step runs on it: the step is reported as failed, with the
//! reason, on the engine that asked for the distribution.

#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

use std::net::TcpListener;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};
use tester::melodium;

const RECV_KEY: &str = "21321321-3213-4213-8213-213213213213";
const SEND_KEY: &str = "31231231-2312-4312-8312-312312312312";
const GROUP_ID: &str = "12312312-3123-4123-8123-123123123123";

fn main() {
    if cfg!(not(unix)) {
        tester::skip("steps use POSIX shell commands");
    }
    tester::cases(&[
        ("maximum_duration", maximum_duration),
        #[cfg(unix)]
        ("killed", killed),
        #[cfg(target_os = "linux")]
        ("silent", silent),
    ])
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

/// Starts a distant engine on `port`.
fn dist(port: u16, duration: &str) -> Child {
    let node = melodium()
        .env("MELODIUM_GROUP_ID", GROUP_ID)
        .env("MELODIUM_DIST_RECV_KEY", RECV_KEY)
        .env("MELODIUM_DIST_SEND_KEY", SEND_KEY)
        .args(["dist", "--localhost", "--port", &port.to_string()])
        .args(["--wait", "30", "--duration", duration])
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to launch Mélodium executable");
    std::thread::sleep(Duration::from_secs(1));
    node
}

/// Engine running `distribution_cut.mel` on the distant engine listening on `port`.
fn engine(port: u16, first: &str) -> Command {
    let mut command = melodium();
    command
        .env("MELODIUM_GROUP_ID", GROUP_ID)
        .env("MELODIUM_SECRET_DIST_REMOTE_KEY", RECV_KEY)
        .env("MELODIUM_SECRET_DIST_SELF_KEY", SEND_KEY)
        .args(["run", "distribution_cut.mel"])
        .args(["--distrib_port", &port.to_string()])
        .args(["--quick", "echo QUICK-RAN", "--first", first])
        .args(["--second", "echo SECOND-RAN"])
        .stdout(Stdio::piped());
    command
}

/// Waits for `child`, which must end within `limit`, and gives its output.
fn wait(name: &str, mut child: Child, limit: Duration) -> (ExitStatus, String) {
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > limit {
            let _ = child.kill();
            let output = child.wait_with_output().unwrap();
            panic!(
                "{name} still running after {} s:\n{}",
                limit.as_secs(),
                String::from_utf8_lossy(&output.stdout)
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let output = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    println!("{name}: {}\n{text}", output.status);
    (output.status, text)
}

/// A step that does not end is stopped after the maximum duration of the distant engine and its
/// grace period, and reported as failed. The step done before is not.
fn maximum_duration() {
    let port = free_port();
    let node = dist(port, "4");
    // The step tells its process, to check that it does not outlive the distant engine.
    let engine = engine(port, "sh -c 'echo PROCESS $$ END; exec sleep 600'")
        .spawn()
        .unwrap();
    let limit = Duration::from_secs(40);
    let (node_status, _) = wait("distant engine", node, limit);
    let (engine_status, output) = wait("engine", engine, limit);

    assert!(output.contains("maximum duration of 4 seconds reached"));
    assert!(
        output.contains(
            "error: first: Stopped as the distant engine reached its maximum duration of 4 seconds"
        ),
        "reason not given"
    );
    assert!(output.contains("test: quick succeeded"));
    assert!(!output.contains("test: quick failed"));
    assert!(output.contains("test: first failed"));
    assert!(!output.contains("test: first succeeded"));
    assert_eq!(node_status.code(), Some(124));
    assert!(engine_status.success(), "{engine_status}");

    #[cfg(unix)]
    {
        let process = output.split("PROCESS ").nth(1).unwrap();
        let process = process.split(' ').next().unwrap().parse().unwrap();
        assert!(
            tester::signal(process, 0).is_err(),
            "the process of the step is still there"
        );
    }
}

/// Runs `first` while the distant engine gets `signal`, and checks that the connection is told as
/// lost and `first` as failed.
#[cfg(unix)]
fn lost(signal: i32, cause: &str) {
    let port = free_port();
    let mut node = dist(port, "60");
    let started = tester::temp_path("distribution_cut", "started");
    let _ = std::fs::remove_file(&started);
    let engine = engine(
        port,
        &format!("sh -c 'touch {}; exec sleep 30'", started.display()),
    )
    // To notice a silent connection sooner.
    .env("MELODIUM_DIST_PROTOCOL_TIMEOUT_SECS", "12")
    .spawn()
    .unwrap();
    let start = Instant::now();
    while !started.exists() && start.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = std::fs::remove_file(&started);
    // What was sent before is received.
    std::thread::sleep(Duration::from_secs(1));
    tester::signal(node.id(), signal).unwrap();
    let limit = Duration::from_secs(40);
    let result = std::panic::catch_unwind(|| wait("engine", engine, limit));
    let _ = node.kill();
    let _ = node.wait();
    let (status, output) = result.unwrap();

    let message = format!("Connection with `worker` lost: {cause}");
    let lines = |start: &str| output.lines().filter(|line| line.contains(start)).count();
    assert_eq!(lines(&format!("error: worker: {message}")), 1);
    assert_eq!(lines(&format!("error: first: {message}")), 1);
    // Asked for afterwards, it cannot run, for the same reason.
    assert_eq!(lines(&format!("error: second: {message}")), 1);
    assert!(!output.contains("Distribution failed"));
    assert!(output.contains("test: quick succeeded"));
    assert!(!output.contains("test: quick failed"));
    assert!(output.contains("test: first failed"));
    assert!(!output.contains("test: first succeeded"));
    assert!(status.success(), "{status}");
}

#[cfg(unix)]
fn killed() {
    lost(9, "closed without notice");
}

/// The connection stays open, and nothing comes anymore.
#[cfg(target_os = "linux")]
fn silent() {
    const SIGSTOP: i32 = 19;
    lost(SIGSTOP, "nothing received from it anymore");
}
