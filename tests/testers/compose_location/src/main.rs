//! Workers requested with `location="compose"`, the executor being a stand-in (see `podman`)
//! running them as processes, so that no container is needed.

#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

#[cfg(unix)]
mod api;
#[cfg(unix)]
mod podman;

#[cfg(not(unix))]
fn main() {
    tester::skip("the stand-in for podman needs a Unix system");
}

#[cfg(unix)]
fn main() {
    // Started as `podman` by melodium, see `Machine::new`.
    if std::env::args()
        .next()
        .is_some_and(|name| name.ends_with("/podman") || name == "podman")
    {
        podman::main();
    }
    unix::main();
}

#[cfg(unix)]
mod unix {
    use crate::api::Api;
    use std::path::PathBuf;
    use std::process::{Command, ExitStatus, Stdio};
    use std::time::{Duration, Instant};
    use tester::{melodium, temp_path};

    const PROGRAM: &str = "compose_location/Compo.toml";

    pub fn main() -> ! {
        tester::cases(&[
            ("chatty_worker", chatty_worker),
            ("chatty_worker_in_debug_mode", chatty_worker_in_debug_mode),
            ("late_output_is_read", late_output_is_read),
            (
                "end_of_the_worker_is_reported",
                end_of_the_worker_is_reported,
            ),
            (
                "failure_of_the_worker_is_reported",
                failure_of_the_worker_is_reported,
            ),
        ])
    }

    /// What a run did.
    struct Run {
        status: ExitStatus,
        /// Standard output, where logs are.
        output: String,
        duration: Duration,
    }

    /// A machine whose `podman` is the stand-in.
    struct Machine {
        directory: PathBuf,
    }

    impl Machine {
        fn new(case: &str) -> Self {
            let directory = temp_path("compose_location", case);
            let _ = std::fs::remove_dir_all(&directory);
            std::fs::create_dir_all(directory.join("bin")).unwrap();
            std::os::unix::fs::symlink(
                std::env::current_exe().unwrap(),
                directory.join("bin/podman"),
            )
            .unwrap();
            Self { directory }
        }

        fn command(&self, entrypoint: &str) -> Command {
            let path = std::env::var("PATH").unwrap_or_default();
            let mut command = melodium();
            command
                .env(
                    "PATH",
                    format!("{}:{path}", self.directory.join("bin").display()),
                )
                .env("FAKE_PODMAN_STATE", &self.directory)
                .env_remove("MELODIUM_API_TOKEN")
                .env_remove("MELODIUM_API_URL")
                .env_remove("COMPOSE_PROJECT_NAME")
                .args(["run", PROGRAM, entrypoint]);
            command
        }

        /// Runs `command`, which must end within `limit`.
        fn run(&self, command: &mut Command, limit: Duration) -> Run {
            // To files, as pipes would need to be read while the run is watched.
            let output = self.directory.join("output");
            let errors = self.directory.join("errors");
            let start = Instant::now();
            let mut child = command
                .stdin(Stdio::null())
                .stdout(std::fs::File::create(&output).unwrap())
                .stderr(std::fs::File::create(&errors).unwrap())
                .spawn()
                .expect("failed to launch Mélodium executable");
            let status = loop {
                if let Some(status) = child.try_wait().unwrap() {
                    break status;
                }
                if start.elapsed() > limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    self.stop_everything();
                    let output = std::fs::read_to_string(&output).unwrap_or_default();
                    panic!(
                        "still running after {} s, last lines:\n{}",
                        limit.as_secs(),
                        last_lines(&output)
                    );
                }
                std::thread::sleep(Duration::from_millis(50));
            };
            let run = Run {
                status,
                output: std::fs::read_to_string(&output).unwrap(),
                duration: start.elapsed(),
            };
            println!("{}", last_lines(&run.output));
            run
        }

        /// Makes the stand-in end what a failed case leaves.
        fn stop_everything(&self) {
            let _ = std::fs::write(self.directory.join("stop"), "");
        }

        /// Containers still running.
        fn running_containers(&self) -> Vec<String> {
            self.list("containers")
                .into_iter()
                .filter(|(_, state)| state == "running")
                .map(|(name, _)| name)
                .collect()
        }

        /// Names and contents of the files of the state `kind`.
        fn list(&self, kind: &str) -> Vec<(String, String)> {
            std::fs::read_dir(self.directory.join(kind))
                .into_iter()
                .flatten()
                .map(|entry| {
                    let entry = entry.unwrap();
                    (
                        entry.file_name().to_string_lossy().to_string(),
                        std::fs::read_to_string(entry.path()).unwrap_or_default(),
                    )
                })
                .collect()
        }
    }

    impl Drop for Machine {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                let _ = std::fs::remove_dir_all(&self.directory);
            }
        }
    }

    fn last_lines(output: &str) -> String {
        let lines: Vec<&str> = output
            .lines()
            .filter(|line| !line.contains("nnnnnnnn") && !line.contains("line 0"))
            .collect();
        lines[lines.len().saturating_sub(15)..].join("\n")
    }

    /// The worker and Compose print more than any buffer on the way holds, while the run lasts
    /// longer than the 10 seconds given to the teardown.
    fn chatty(case: &str, debug: bool) {
        let machine = Machine::new(case);
        let mut command = machine.command("chatty");
        command
            .env("FAKE_PODMAN_NOISE", "3000000")
            .env("FAKE_PODMAN_SLOW_NETWORK", "true");
        if debug {
            command.env("MELODIUM_COMPOSE_DEBUG", "true");
        }
        let run = machine.run(&mut command, Duration::from_secs(60));

        let received = run.output.matches("debug: chatty: line 0").count();
        assert_eq!(received, 20_000, "lines received");
        assert!(run.output.contains("debug: chatty: THE-END"), "last line");
        assert!(run.status.success(), "{}", run.status);
        assert_eq!(machine.running_containers(), Vec::<String>::new());
    }

    fn chatty_worker() {
        chatty("chatty", false);
    }

    fn chatty_worker_in_debug_mode() {
        chatty("chatty_debug", true);
    }

    /// The output of a command is read until its end, even once its process has ended: what it
    /// prints last may still be on its way.
    fn late_output_is_read() {
        let machine = Machine::new("late");
        let run = machine.run(&mut machine.command("late"), Duration::from_secs(60));
        assert!(run.status.success(), "{}", run.status);
        assert!(run.output.contains("debug: late: EARLY-LINE"));
        assert!(run.output.contains("debug: late: LATE-LINE"));
    }

    /// With a token, the end of the worker is told to the API once it has ended, not before.
    fn end_of_the_worker_is_reported() {
        let machine = Machine::new("reported");
        let api = Api::start();
        let run = machine.run(
            api.give_to(&mut machine.command("long")),
            Duration::from_secs(60),
        );
        assert!(run.status.success(), "{}", run.status);
        assert!(run.duration > Duration::from_secs(13));

        let requests = api.requests();
        let paths: Vec<&str> = requests.iter().map(|(path, _, _)| path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "/execution/run/start",
                "/execution/run/launched",
                "/execution/run/ended"
            ]
        );
        let lasted = requests[2].2 - requests[1].2;
        assert!(
            lasted > Duration::from_secs(13),
            "told as ended {lasted:?} after its launch, with a step of 13 s"
        );
        assert!(
            requests[2].1.contains(r#""result":{"success":null}"#),
            "{}",
            requests[2].1
        );
        assert_eq!(machine.running_containers(), Vec::<String>::new());
    }

    /// A worker ending on a failure, long after its start, is told as such to the API.
    fn failure_of_the_worker_is_reported() {
        let machine = Machine::new("failure");
        let api = Api::start();
        let pids = machine.directory.join("pids");
        std::thread::spawn(move || {
            let worker = loop {
                if let Some(worker) = std::fs::read_dir(&pids)
                    .ok()
                    .and_then(|mut pids| pids.next())
                {
                    break worker.unwrap().path();
                }
                std::thread::sleep(Duration::from_millis(50));
            };
            std::thread::sleep(Duration::from_secs(12));
            let pid = std::fs::read_to_string(worker).unwrap().parse().unwrap();
            tester::signal(pid, 9).unwrap();
        });
        machine.run(
            api.give_to(&mut machine.command("long")),
            Duration::from_secs(60),
        );
        let requests = api.requests();
        let (path, body, _) = requests.last().unwrap();
        assert_eq!(path, "/execution/run/ended");
        assert!(
            body.contains(r#""result":{"failure":["Compose exit code 137"]}"#),
            "{body}"
        );
    }
}
