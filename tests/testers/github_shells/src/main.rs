//! Scripts of GitHub Actions `run` steps run on Windows, without PowerShell 7 too.
//!
//! Without `shell`, `githubCommand` runs scripts with `pwsh`, or with Windows PowerShell when
//! `pwsh` isn't in `PATH`, as on Windows Server. The program runs here with a `PATH` holding no
//! `pwsh.exe`. PowerShell scripts give their exit code, or else the one of the last program they
//! ran.

#![cfg_attr(not(windows), allow(dead_code))]

use std::ffi::OsString;
use std::path::PathBuf;
use tester::{cases, melodium, skip};

const OUTPUT: &str = "github_shell_output.log";
const ERRORS: &str = "github_shell_errors.log";
const EXIT: &str = "github_shell_exit.log";

fn main() {
    if !cfg!(windows) {
        skip("runs Windows shells");
    }
    cases(&[
        ("default_shell_without_pwsh", default_shell_without_pwsh),
        ("last_program_exit_code", last_program_exit_code),
        ("cmd_shell", cmd_shell),
    ])
}

/// `PATH` without the directories holding `pwsh.exe`.
fn path_without_pwsh() -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let kept: Vec<PathBuf> = std::env::split_paths(&path)
        .filter(|directory| !directory.join("pwsh.exe").is_file())
        .collect();
    std::env::join_paths(kept).unwrap()
}

/// Runs `script` with `shell`, or the default shell if empty, and gives its output and exit
/// code.
fn run(shell: &str, script: &str, path: Option<OsString>) -> (String, String) {
    for file in [OUTPUT, ERRORS, EXIT] {
        let _ = std::fs::remove_file(file);
    }
    let mut command = melodium();
    command
        .args(["run", "github_shells.mel"])
        .args(["--shell", shell])
        .args(["--script", script]);
    if let Some(path) = path {
        command.env("PATH", path);
    }
    let status = command.status().unwrap();
    let output = std::fs::read_to_string(OUTPUT).unwrap_or_default();
    let errors = std::fs::read_to_string(ERRORS).unwrap_or_default();
    let exit = std::fs::read_to_string(EXIT).unwrap_or_default();
    println!("output: {output:?}\nerrors: {errors:?}\nexit: {exit:?}");
    assert!(status.success(), "melodium exited with {status}");
    (output.trim_end().to_string(), exit)
}

fn default_shell_without_pwsh() {
    // Read as UTF-8, the text has 10 characters; read in an ANSI code page, `é` makes two.
    let (output, exit) = run(
        "",
        "$text = \"Pingouin é\"\r\nWrite-Output $text.Length\r\nexit 5\r\n",
        Some(path_without_pwsh()),
    );
    assert_eq!(output, "10");
    assert_eq!(exit, "5");
}

/// Without `exit`, a PowerShell script gives the exit code of the last program it ran.
fn last_program_exit_code() {
    let (output, exit) = run(
        "powershell",
        "Write-Output Pingouin\r\ncmd /c exit 7\r\n",
        None,
    );
    assert_eq!(output, "Pingouin");
    assert_eq!(exit, "7");
}

fn cmd_shell() {
    let (output, exit) = run("cmd", "@echo Pingouin\r\n@exit /b 6\r\n", None);
    assert_eq!(output, "Pingouin");
    assert_eq!(exit, "6");
}
