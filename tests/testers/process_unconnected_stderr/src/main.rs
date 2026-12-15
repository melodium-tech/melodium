//! A command writing on its standard error output, left unconnected, runs to its end: what it
//! writes there is discarded, and its pipe stays open rather than making its next write fail
//! (SIGPIPE on Unix, broken pipe on Windows).
//!
//! The command writes on its standard error output several times, a while apart, then writes
//! `done` in a file. On Windows it is run by `cmd`, elsewhere by `sh`.

use tester::{cases, melodium};

const MARKER: &str = "unconnected_stderr.log";

/// The command, as Mélodium literals of its program and arguments.
fn command() -> (&'static str, &'static str) {
    if cfg!(windows) {
        (
            r#""cmd""#,
            r#"["/c", "echo trace 1>&2& ping -n 2 127.0.0.1 >nul& echo trace 1>&2& ping -n 2 127.0.0.1 >nul& echo trace 1>&2& echo done>unconnected_stderr.log"]"#,
        )
    } else {
        (
            r#""sh""#,
            r#"["-c", "for i in 1 2 3 4 5; do echo trace $i >&2; sleep 0.1; done; echo done > unconnected_stderr.log"]"#,
        )
    }
}

fn main() {
    cases(&[("unconnected_stderr", unconnected_stderr)])
}

fn unconnected_stderr() {
    let _ = std::fs::remove_file(MARKER);
    let (program, arguments) = command();
    let status = melodium()
        .args(["run", "--parse-arguments", "process_unconnected_stderr.mel"])
        .args(["--program", program])
        .args(["--arguments", arguments])
        .status()
        .unwrap();
    let content = std::fs::read_to_string(MARKER);
    let _ = std::fs::remove_file(MARKER);
    assert!(status.success(), "melodium exited with {status}");
    match content {
        Ok(content) => assert_eq!(
            content.trim(),
            "done",
            "command did not reach its end: {MARKER} contains {content:?}"
        ),
        Err(err) => panic!("command did not reach its end: cannot read {MARKER}: {err}"),
    }
}
