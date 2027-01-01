//! Workers requested without token: `location="compose"` needs none, so nothing is said about it
//! unless reporting was asked for. No container is started, `podman` and `docker` being stand-ins
//! that always fail.

#![cfg_attr(not(unix), allow(dead_code))]

use std::path::PathBuf;

fn main() {
    if cfg!(not(unix)) {
        tester::skip("the stand-ins for podman and docker are shell scripts");
    }
    tester::cases(&[
        ("compose_needs_no_token", compose_needs_no_token),
        ("reporting_needs_a_token", reporting_needs_a_token),
        ("api_needs_a_token", api_needs_a_token),
    ])
}

/// Folder where `podman` and `docker` always fail.
fn executors() -> PathBuf {
    let folder = tester::temp_path("compose_without_token", "bin");
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["podman", "docker"] {
        let path = folder.join(name);
        std::fs::write(&path, "#!/bin/sh\nexit 1\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    folder
}

/// Gives the lines displayed when requesting a worker in `location`.
fn displayed(location: &str, options: &[&str]) -> Vec<String> {
    let executors = executors();
    let path = std::env::var("PATH").unwrap_or_default();
    let output = tester::melodium()
        .env("PATH", format!("{}:{path}", executors.display()))
        .env_remove("MELODIUM_API_TOKEN")
        // Nothing listens there.
        .env("MELODIUM_API_URL", "http://127.0.0.1:9")
        .arg("run")
        .args(options)
        .args(["compose_without_token.mel", "--location", location])
        .output()
        .expect("failed to launch Mélodium executable");
    let _ = std::fs::remove_dir_all(&executors);
    let output = String::from_utf8_lossy(&output.stdout).to_string();
    println!("{output}");
    output.lines().map(str::to_string).collect()
}

fn about_tokens(lines: &[String]) -> Vec<&String> {
    lines
        .iter()
        .filter(|line| line.to_lowercase().contains("token"))
        .collect()
}

fn compose_needs_no_token() {
    let lines = displayed("compose", &[]);
    // The worker was requested.
    assert!(lines.iter().any(|line| line.contains("No executor")));
    assert!(about_tokens(&lines).is_empty());
}

fn reporting_needs_a_token() {
    for options in [
        &["--api-report"][..],
        &["--api-report", "--api-report-disable-status"],
    ] {
        let lines = displayed("compose", options);
        assert!(lines.iter().any(|line| line.contains("No executor")));
        let errors = about_tokens(&lines);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("error: quiet: MELODIUM_API_TOKEN is not set"));
    }
}

fn api_needs_a_token() {
    let lines = displayed("api", &[]);
    let errors = about_tokens(&lines);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("error: quiet: MELODIUM_API_TOKEN is not set"));
}
