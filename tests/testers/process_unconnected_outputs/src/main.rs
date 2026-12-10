//! A command writing on an output left unconnected runs to its end: what it writes there is
//! discarded, and its pipe stays open rather than making its next write fail (SIGPIPE on Unix).
//!
//! The command writes on its standard error output three times, a while apart, then on its
//! standard output, and exits with 3. On Windows it is run by `cmd`, elsewhere by `sh`.

use tester::{cases, melodium};

const OUTPUT: &str = "unconnected_output.log";
const EXIT: &str = "unconnected_exit.log";

/// The command, as Mélodium literals of its program and arguments.
fn command() -> (&'static str, &'static str) {
    if cfg!(windows) {
        (
            r#""cmd""#,
            r#"["/c", "echo trace 1>&2& ping -n 2 127.0.0.1 >nul& echo trace 1>&2& ping -n 2 127.0.0.1 >nul& echo trace 1>&2& echo Pingouin& exit 3"]"#,
        )
    } else {
        (
            r#""sh""#,
            r#"["-c", "for i in 1 2 3; do echo trace $i >&2; sleep 0.3; done; echo Pingouin; exit 3"]"#,
        )
    }
}

fn main() {
    cases(&[("unconnected_stderr", unconnected_stderr)])
}

fn unconnected_stderr() {
    for file in [OUTPUT, EXIT] {
        let _ = std::fs::remove_file(file);
    }
    let (program, arguments) = command();
    let status = melodium()
        .args(["run", "--parse-arguments", "process_unconnected_outputs.mel"])
        .args(["--program", program])
        .args(["--arguments", arguments])
        .status()
        .unwrap();
    let output = std::fs::read_to_string(OUTPUT).unwrap_or_default();
    let exit = std::fs::read_to_string(EXIT).unwrap_or_default();
    println!("output: {output:?}\nexit: {exit:?}");
    assert!(status.success(), "melodium exited with {status}");
    assert_eq!(output.trim_end(), "Pingouin");
    assert_eq!(exit, "3");
}
