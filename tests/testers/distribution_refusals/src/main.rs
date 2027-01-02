//! `melodium dist` keeps accepting connections until one sends a valid, accepted ask of
//! distribution: a client sending garbage, a client stalling its TLS handshake, or an
//! engine asking with a wrong key is refused, logged with its address and the reason,
//! and closed, without ending the worker nor delaying the right engine. A `--wait`
//! timeout with nobody connecting is not a run: the worker exits with an error.
//! An engine waits for a worker that does not listen yet, for a limited time.
//! The worker tells where it listens, which connection it accepted, and why it could
//! not listen, on its output and in its `--logs` file.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{exit, Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use tester::melodium;

const DIST_PORT: u16 = 28019;
// Time given to `melodium dist` to bind its port before clients dial it.
const BIND_TIME: Duration = Duration::from_millis(500);
// Time given to the orchestrators and to the worker to end on their own.
const EXIT_TIMEOUT: Duration = Duration::from_secs(30);

const RECV_KEY: &str = "2f6e2a2e-6b4b-5a2e-9b3e-2f6a2e6b4b5a";
const SEND_KEY: &str = "5a2e6b4b-2f6e-2a2e-9b3e-6b4b5a2e2f6a";
const WRONG_KEY: &str = "00000000-1111-2222-3333-444444444444";
const GROUP_ID: &str = "9c4f1d2a-3b5e-4a7c-8d9f-0a1b2c3d4e5f";

fn spawn_dist() -> Child {
    spawn_dist_with(&[])
}

fn spawn_dist_with(options: &[&str]) -> Child {
    melodium()
        .env("MELODIUM_GROUP_ID", GROUP_ID)
        .arg("dist")
        .arg("--localhost")
        .arg("--port")
        .arg(DIST_PORT.to_string())
        .args(options)
        .env("MELODIUM_DIST_RECV_KEY", RECV_KEY)
        .env("MELODIUM_DIST_SEND_KEY", SEND_KEY)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to launch Mélodium executable")
}

/// Orchestrator of `process_distributed.mel`, asking the distribution with `remote_key`.
fn orchestrator(remote_key: &str) -> Command {
    orchestrator_of(Path::new("process_distributed.mel"), remote_key)
}

fn orchestrator_of(program: &Path, remote_key: &str) -> Command {
    let mut command = melodium();
    command
        .env("MELODIUM_GROUP_ID", GROUP_ID)
        .arg("run")
        .arg(program)
        .arg("--distrib_port")
        .arg(DIST_PORT.to_string())
        .env("MELODIUM_SECRET_DIST_REMOTE_KEY", remote_key)
        .env("MELODIUM_SECRET_DIST_SELF_KEY", SEND_KEY);
    command
}

fn wait_with_timeout(child: &mut Child, timeout: Duration) -> Option<std::process::ExitStatus> {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    return None;
                }
                sleep(Duration::from_millis(100));
            }
            Err(_) => return None,
        }
    }
}

fn clear_run_files() {
    let _ = std::fs::remove_file("ok.log");
    let _ = std::fs::remove_file("failure.log");
    let _ = std::fs::remove_file("reply.log");
    let _ = std::fs::remove_file("dist.log");
}

fn run_the_right_engine() {
    run_to_its_reply(orchestrator(RECV_KEY))
}

fn run_to_its_reply(mut engine: Command) {
    let mut right_engine = engine
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to launch Mélodium executable");

    let status = wait_with_timeout(&mut right_engine, EXIT_TIMEOUT);
    let _ = right_engine.kill();

    match status {
        Some(status) if status.success() => {}
        Some(status) => panic!("the right engine failed with status {status}"),
        None => panic!("the right engine did not end on its own in time"),
    }

    match std::fs::read_to_string("reply.log") {
        Ok(reply) => assert_eq!(reply, "Pingouin", "unexpected reply"),
        Err(err) => panic!("no reply written: {err}"),
    }
}

fn wait_dist_end(dist: &mut Child) {
    let status = wait_with_timeout(dist, EXIT_TIMEOUT);
    match status {
        Some(status) if status.success() => {}
        Some(status) => panic!("melodium dist exited with status {status}"),
        None => {
            let _ = dist.kill();
            panic!("melodium dist did not end on its own in time")
        }
    }
}

/// A `--wait` timeout with nobody connecting is not a run: the worker says so and
/// exits with a non-zero code, instead of looking like a successful one.
fn wait_timeout_exits_with_an_error() {
    clear_run_files();

    let output = melodium()
        .args([
            "dist",
            "--localhost",
            "--port",
            "0",
            "--wait",
            "1",
            "--logs",
            "dist.log",
        ])
        .env("MELODIUM_DIST_RECV_KEY", RECV_KEY)
        .env("MELODIUM_DIST_SEND_KEY", SEND_KEY)
        .output()
        .expect("failed to launch Mélodium executable");

    assert_eq!(
        output.status.code(),
        Some(1),
        "wait timeout must exit with an error: {:?}",
        output
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no distribution was launched"), "{stderr}");

    // The port chosen by the system is told, and so is the timeout, both on the output
    // and in the logs file.
    let stdout = String::from_utf8_lossy(&output.stdout);
    let logs = std::fs::read_to_string("dist.log").unwrap_or_default();
    for text in [&*stdout, &*logs] {
        assert!(
            text.contains("Listening on 127.0.0.1:"),
            "listening not logged: {text}"
        );
        assert!(
            !text.contains("Listening on 127.0.0.1:0 "),
            "port chosen by the system not logged: {text}"
        );
        assert!(text.contains("with TLS"), "TLS not logged: {text}");
        assert!(
            text.contains("No distant engine asked for distribution within 1s"),
            "timeout not logged: {text}"
        );
    }
}

/// A port already taken is not listened on: the worker says why, instead of panicking,
/// and exits with an error.
fn port_in_use_exits_with_an_error() {
    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("cannot bind a port");
    let port = taken.local_addr().unwrap().port();

    let output = melodium()
        .args([
            "dist",
            "--localhost",
            "--port",
            &port.to_string(),
            "--wait",
            "1",
        ])
        .env("MELODIUM_DIST_RECV_KEY", RECV_KEY)
        .env("MELODIUM_DIST_SEND_KEY", SEND_KEY)
        .output()
        .expect("failed to launch Mélodium executable");

    assert_eq!(
        output.status.code(),
        Some(1),
        "a port in use must exit with an error: {:?}",
        output
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stdout.contains(&format!("Cannot listen on 127.0.0.1:{port}")),
        "bind failure not logged: {stdout}"
    );
    assert!(!stderr.contains("panicked"), "{stderr}");
}

/// A client sending garbage instead of TLS, then an engine asking with a wrong key,
/// then the right engine: the two first are refused, logged, and closed, and the
/// right engine runs.
fn garbage_then_wrong_key_then_the_right_engine_runs() {
    clear_run_files();

    let mut dist = spawn_dist();
    sleep(BIND_TIME);

    // A client speaking garbage: its TLS handshake fails, the worker goes on waiting
    // while the connection is still open.
    let mut garbage = TcpStream::connect(("127.0.0.1", DIST_PORT))
        .expect("failed to connect to the distribution worker");
    garbage
        .write_all(b"this is not a TLS handshake, only garbage bytes for the listener")
        .unwrap();
    garbage.flush().unwrap();

    // An engine asking with a wrong key: its TLS handshake succeeds, its ask is
    // refused, and the orchestrating program writes its failure out while the worker
    // goes on waiting.
    let mut wrong_key = orchestrator(WRONG_KEY)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to launch Mélodium executable");

    let wrong_key_status = wait_with_timeout(&mut wrong_key, EXIT_TIMEOUT);
    let _ = wrong_key.kill();
    match wrong_key_status {
        Some(status) if status.success() => {}
        Some(status) => panic!("the wrong-key engine ended with status {status}"),
        None => panic!("the wrong-key engine did not end on its own in time"),
    }
    match std::fs::read_to_string("failure.log") {
        Ok(failure) => assert!(
            failure.contains("Cannot distribute"),
            "unexpected failure written by the wrong-key engine: {failure}"
        ),
        Err(err) => panic!("the wrong-key engine wrote no failure out: {err}"),
    }
    assert!(
        !std::path::Path::new("reply.log").exists(),
        "the wrong-key engine got a reply"
    );
    assert!(
        !std::path::Path::new("ok.log").exists(),
        "the wrong-key engine got its distribution started"
    );

    // The worker refused both attempts without ending: the right engine runs now.
    drop(garbage);
    run_the_right_engine();
    wait_dist_end(&mut dist);

    let output = dist.wait_with_output().expect("worker already reaped");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("refused"), "no refusal logged: {stdout}");
    assert_eq!(
        stdout.matches("the key is not the expected one").count(),
        1,
        "the wrong key was not asked once: {stdout}"
    );
    assert!(
        stdout.contains("the key is not the expected one"),
        "wrong key reason not logged: {stdout}"
    );
    for expected in [
        format!("Listening on 127.0.0.1:{DIST_PORT} with TLS"),
        "accepted, distribution taken by run".to_string(),
        "Distribution launched".to_string(),
    ] {
        assert!(
            stdout.contains(&expected),
            "'{expected}' not logged: {stdout}"
        );
    }
}

/// A client opening TCP and never speaking does not hold the listener: the right
/// engine connects while the stalled handshake is still pending, and runs.
fn a_stalled_handshake_does_not_delay_the_right_engine() {
    clear_run_files();

    let mut dist = spawn_dist();
    sleep(BIND_TIME);

    // A client opening TCP and never speaking: its handshake stays pending.
    let stalled = TcpStream::connect(("127.0.0.1", DIST_PORT))
        .expect("failed to connect to the distribution worker");

    run_the_right_engine();
    wait_dist_end(&mut dist);

    drop(stalled);
}

/// Accepts connections on the port of the worker, and closes them once they speak, as Docker
/// does for the port of a container where nothing listens yet.
fn close_connections_during(duration: Duration) -> usize {
    let listener = TcpListener::bind(("127.0.0.1", DIST_PORT)).expect("cannot bind the port");
    listener.set_nonblocking(true).unwrap();
    let start = Instant::now();
    let mut closed = 0;
    while start.elapsed() < duration {
        if let Ok((mut stream, _)) = listener.accept() {
            stream.set_nonblocking(false).unwrap();
            let _ = stream.read(&mut [0; 4096]);
            closed += 1;
        }
        sleep(Duration::from_millis(20));
    }
    closed
}

/// The port of the worker first closes connections, then refuses them, before the worker
/// listens: the engine waits for it, and runs.
fn a_worker_listening_late_is_waited_for() {
    late_worker(orchestrator(RECV_KEY), &[]);
}

/// Without TLS, a connection closed at once is only noticed when waiting for the answer.
fn a_worker_listening_late_without_tls_is_waited_for() {
    let program = std::fs::read_to_string("process_distributed.mel").unwrap();
    let plain = program.replace("|new_access", "|new_plain_access");
    assert_ne!(program, plain);
    let path = tester::temp_path("distribution_refusals", "plain.mel");
    std::fs::write(&path, plain).unwrap();

    late_worker(orchestrator_of(&path, RECV_KEY), &["--disable-tls"]);
    let _ = std::fs::remove_file(&path);
}

fn late_worker(engine: Command, options: &[&str]) {
    clear_run_files();

    let engine = std::thread::spawn(|| run_to_its_reply(engine));
    let closed = close_connections_during(Duration::from_secs(4));
    sleep(Duration::from_secs(1));
    let mut dist = spawn_dist_with(options);

    let engine = engine.join();
    if engine.is_err() {
        let _ = dist.kill();
    }
    engine.expect("the right engine failed");
    wait_dist_end(&mut dist);
    assert!(closed > 1, "{closed} connections closed");
}

/// Nothing ever listens: the engine gives up, and tells why.
fn a_worker_never_listening_is_given_up() {
    clear_run_files();

    let start = Instant::now();
    let mut engine = orchestrator(RECV_KEY)
        .env("MELODIUM_DIST_CONNECT_TIMEOUT_SECS", "2")
        .stdout(Stdio::null())
        .spawn()
        .expect("failed to launch Mélodium executable");
    let status = wait_with_timeout(&mut engine, EXIT_TIMEOUT);
    let _ = engine.kill();
    assert!(status.is_some(), "the engine did not end on its own");
    assert!(start.elapsed() >= Duration::from_secs(2));

    let failure = std::fs::read_to_string("failure.log").expect("no failure written");
    assert!(
        failure.contains("Distant engine not reached within 2 seconds: "),
        "unexpected failure: {failure}"
    );
}

fn main() {
    if std::env::var("CI").is_ok() && cfg!(target_env = "msvc") {
        // On CI for Windows MSVC, for now, we skip tests involving TLS because schannel is not able to register custom certificates.
        exit(0);
    }

    tester::cases(&[
        (
            "wait_timeout_exits_with_an_error",
            wait_timeout_exits_with_an_error,
        ),
        (
            "port_in_use_exits_with_an_error",
            port_in_use_exits_with_an_error,
        ),
        (
            "garbage_then_wrong_key_then_the_right_engine_runs",
            garbage_then_wrong_key_then_the_right_engine_runs,
        ),
        (
            "a_stalled_handshake_does_not_delay_the_right_engine",
            a_stalled_handshake_does_not_delay_the_right_engine,
        ),
        (
            "a_worker_listening_late_is_waited_for",
            a_worker_listening_late_is_waited_for,
        ),
        (
            "a_worker_listening_late_without_tls_is_waited_for",
            a_worker_listening_late_without_tls_is_waited_for,
        ),
        (
            "a_worker_never_listening_is_given_up",
            a_worker_never_listening_is_given_up,
        ),
    ]);
}
