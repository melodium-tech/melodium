use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Runs `interruption_signals_sleeper.mel`, running `sleep <duration>` as child process.
fn sleeper(duration: &str) -> Child {
    run(&["interruption_signals_sleeper.mel", "--duration", duration])
}

/// Number of `sleep <duration>` processes running.
fn sleeping_children(duration: &str) -> usize {
    let expected = format!("sleep {duration}");
    match std::fs::read_dir("/proc") {
        Ok(entries) => entries
            .filter_map(|entry| std::fs::read(entry.ok()?.path().join("cmdline")).ok())
            .filter(|cmdline| {
                String::from_utf8_lossy(cmdline)
                    .trim_end_matches('\0')
                    .replace('\0', " ")
                    == expected
            })
            .count(),
        Err(_) => {
            let output = Command::new("ps").args(["-eo", "args"]).output().unwrap();
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .filter(|line| line.trim() == expected)
                .count()
        }
    }
}

fn run(args: &[&str]) -> Child {
    let child = tester::melodium()
        .arg("run")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_secs(3));
    child
}

fn signal(child: &Child, signal: i32) {
    tester::signal(child.id(), signal).unwrap();
}

fn second_signal_stops_right_away() {
    let duration = "61.1";
    let child = sleeper(duration);
    assert_eq!(sleeping_children(duration), 1);

    let start = Instant::now();
    signal(&child, tester::SIGINT);
    std::thread::sleep(Duration::from_millis(500));
    signal(&child, tester::SIGINT);
    let output = child.wait_with_output().unwrap();

    assert_eq!(output.status.code(), Some(130));
    assert!(start.elapsed() < Duration::from_secs(5));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("interrupted by SIGINT, ending within 10 seconds"),
        "{}",
        stdout
    );
    assert!(
        stdout.contains("interrupted again by SIGINT, stopping"),
        "{}",
        stdout
    );
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(sleeping_children(duration), 0);
}

fn running_tracks_are_stopped_after_the_grace_period() {
    let duration = "61.2";
    let child = sleeper(duration);

    let start = Instant::now();
    signal(&child, tester::SIGTERM);
    let output = child.wait_with_output().unwrap();

    assert_eq!(output.status.code(), Some(143));
    assert!(start.elapsed() >= Duration::from_secs(10));
    assert!(start.elapsed() < Duration::from_secs(15));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("still running at the end of the grace period, stopping"),
        "{}",
        stdout
    );
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(sleeping_children(duration), 0);
}

fn models_end_within_the_grace_period() {
    let child = run(&["interruption_signals_server.mel"]);

    let start = Instant::now();
    signal(&child, tester::SIGHUP);
    let output = child.wait_with_output().unwrap();

    assert_eq!(output.status.code(), Some(129));
    assert!(start.elapsed() < Duration::from_secs(5));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("interrupted by SIGHUP"), "{}", stdout);
    assert!(!stdout.contains("stopping"), "{}", stdout);
}

/// Keeps `child`, writing its logs to a named pipe nobody reads, from exiting: its engine has
/// ended, and it is still flushing. A signal must end it.
fn signal_ends_a_flush(command: &str, args: &[&str], mut peer: Option<Command>) {
    let pipe = tester::temp_path("interruption_signals", &format!("{command}.fifo"));
    let _ = std::fs::remove_file(&pipe);
    assert!(Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap()
        .success());

    let mut child = tester::melodium()
        .arg(command)
        .arg("--logs")
        .arg(&pipe)
        .args(args)
        .envs(DIST_ENVIRONMENT)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_secs(1));
    if let Some(peer) = &mut peer {
        let output = peer.envs(DIST_ENVIRONMENT).output().unwrap();
        assert!(output.status.success(), "{output:?}");
    }
    std::thread::sleep(Duration::from_secs(3));
    assert!(child.try_wait().unwrap().is_none(), "not flushing");

    let start = Instant::now();
    signal(&child, tester::SIGTERM);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&pipe);
            panic!("still running 15 s after SIGTERM");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let _ = std::fs::remove_file(&pipe);
    assert_eq!(status.code(), Some(143));
    assert!(start.elapsed() < Duration::from_secs(8));
}

const DIST_PORT: &str = "28215";
const DIST_ENVIRONMENT: [(&str, &str); 5] = [
    ("MELODIUM_GROUP_ID", "21521521-5215-4215-8215-215215215215"),
    (
        "MELODIUM_DIST_RECV_KEY",
        "15215215-2152-4152-8152-152152152152",
    ),
    (
        "MELODIUM_DIST_SEND_KEY",
        "52152152-1521-4521-8521-521521521521",
    ),
    (
        "MELODIUM_SECRET_DIST_REMOTE_KEY",
        "15215215-2152-4152-8152-152152152152",
    ),
    (
        "MELODIUM_SECRET_DIST_SELF_KEY",
        "52152152-1521-4521-8521-521521521521",
    ),
];

fn run_still_flushing_is_ended() {
    signal_ends_a_flush(
        "run",
        &["interruption_signals_sleeper.mel", "--duration", "0"],
        None,
    );
}

fn dist_still_flushing_is_ended() {
    let mut peer = tester::melodium();
    peer.args([
        "run",
        "process_distributed.mel",
        "--distrib_port",
        DIST_PORT,
    ]);
    signal_ends_a_flush(
        "dist",
        &["--localhost", "--port", DIST_PORT, "--wait", "10"],
        Some(peer),
    );
}

pub fn run_cases() -> ! {
    let mut cases: Vec<(&str, fn())> = Vec::new();
    cases.push((
        "second_signal_stops_right_away",
        second_signal_stops_right_away,
    ));
    cases.push((
        "running_tracks_are_stopped_after_the_grace_period",
        running_tracks_are_stopped_after_the_grace_period,
    ));
    cases.push((
        "models_end_within_the_grace_period",
        models_end_within_the_grace_period,
    ));
    cases.push(("run_still_flushing_is_ended", run_still_flushing_is_ended));
    cases.push(("dist_still_flushing_is_ended", dist_still_flushing_is_ended));
    tester::cases(&cases)
}
