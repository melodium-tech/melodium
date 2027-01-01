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
            ("ended_service_is_named", ended_service_is_named),
            (
                "secrets_printed_by_a_service_are_masked",
                secrets_printed_by_a_service_are_masked,
            ),
            (
                "secrets_printed_by_a_service_ending_at_once_are_masked",
                secrets_printed_by_a_service_ending_at_once_are_masked,
            ),
            (
                "workers_starting_together_are_apart",
                workers_starting_together_are_apart,
            ),
            (
                "interrupted_worker_leaves_nothing",
                interrupted_worker_leaves_nothing,
            ),
            (
                "stopped_worker_leaves_nothing",
                stopped_worker_leaves_nothing,
            ),
            ("volumes_belong_to_one_worker", volumes_belong_to_one_worker),
        ])
    }

    /// What a run did.
    struct Run {
        status: ExitStatus,
        /// Standard output, where logs are.
        output: String,
        /// Standard error output, where the debug mode prints.
        errors: String,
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
            self.run_then(command, limit, |_| {})
        }

        /// Same as `run`, giving its process to `started`.
        fn run_then(
            &self,
            command: &mut Command,
            limit: Duration,
            started: impl FnOnce(u32),
        ) -> Run {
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
            started(child.id());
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
                errors: std::fs::read_to_string(&errors).unwrap(),
                duration: start.elapsed(),
            };
            println!("{}", last_lines(&run.output));
            run
        }

        /// Makes the stand-in end what a failed case leaves.
        fn stop_everything(&self) {
            let _ = std::fs::write(self.directory.join("stop"), "");
        }

        /// Asserts that no container, network nor volume is left, waiting for a removal still going on.
        fn assert_nothing_left(&self) {
            let start = Instant::now();
            loop {
                let left: Vec<(String, String)> = ["projects", "containers", "networks", "volumes"]
                    .iter()
                    .flat_map(|kind| self.list(kind))
                    .collect();
                if left.is_empty() {
                    break;
                }
                assert!(start.elapsed() < Duration::from_secs(20), "left: {left:?}");
                std::thread::sleep(Duration::from_millis(100));
            }
        }

        /// Projects `compose up` was called for.
        fn projects(&self) -> Vec<String> {
            let calls = std::fs::read_to_string(self.directory.join("calls")).unwrap();
            calls
                .lines()
                .filter(|call| call.starts_with("compose") && call.contains(" up "))
                .map(|call| {
                    let (_, name) = call.split_once("--project-name ").expect("no project name");
                    name.split(' ').next().unwrap().to_string()
                })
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
        machine.assert_nothing_left();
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
        machine.assert_nothing_left();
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
        machine.assert_nothing_left();
    }

    const PASSWORD: &str = "compose-password-sentinel";
    const KEY: &str = "compose-key-first-line\ncompose-key-second-line";

    /// Command of `entrypoint`, whose service container receives secrets and prints them.
    fn with_secrets(machine: &Machine, entrypoint: &str) -> Command {
        let mut command = machine.command(entrypoint);
        command
            .env("MELODIUM_SECRET_COMPOSE_PASSWORD", PASSWORD)
            .env("MELODIUM_SECRET_COMPOSE_KEY", KEY);
        command
    }

    /// The service container that stopped the worker is named as in the program, with its exit
    /// code then what it printed.
    fn ended_service_is_named() {
        let machine = Machine::new("service");
        let run = machine.run(
            &mut with_secrets(&machine, "service"),
            Duration::from_secs(60),
        );
        let named = run
            .output
            .find("error: worker: service container `database` exited with code 3")
            .expect("container not named");
        let printed = run
            .output
            .find("error: worker: SERVICE-BROKE")
            .expect("output of the container not displayed");
        assert!(named < printed);
        // Those Compose stopped are not blamed.
        assert!(!run.output.contains("container `ci`"));
        assert!(!run.output.contains("Compose exited with code"));
        machine.assert_nothing_left();
    }

    /// Asserts that no value of a secret is in what `run` displayed, nor in what the API got,
    /// apart from the request of the worker, which gives them on purpose.
    fn assert_masked(run: &Run, api: &Api) {
        let told: String = api
            .requests()
            .into_iter()
            .filter(|(path, _, _)| !path.ends_with("/start"))
            .map(|(_, body, _)| body)
            .collect();
        for (place, text) in [
            ("output", &run.output),
            ("errors", &run.errors),
            ("API", &told),
        ] {
            for value in [PASSWORD].into_iter().chain(KEY.lines()) {
                assert!(!text.contains(value), "'{value}' found in {place}: {text}");
            }
        }
        // The lines are there, without the values.
        assert!(
            run.output.contains("password is <secret \"password\">"),
            "{}",
            run.output
        );
    }

    fn secrets_printed_by_a_service_are_masked() {
        let machine = Machine::new("secrets");
        let api = Api::start();
        let run = machine.run(
            api.give_to(with_secrets(&machine, "service").env("MELODIUM_COMPOSE_DEBUG", "true")),
            Duration::from_secs(60),
        );
        assert!(run.output.contains("SERVICE-BROKE"));
        assert!(run.errors.contains("SERVICE-BROKE"), "{}", run.errors);
        let requests = api.requests();
        let (path, body, _) = requests.last().unwrap();
        assert_eq!(path, "/execution/run/ended");
        assert!(
            body.contains("service container `database` exited with code 3"),
            "{body}"
        );
        assert_masked(&run, &api);
    }

    fn secrets_printed_by_a_service_ending_at_once_are_masked() {
        let machine = Machine::new("secrets_at_once");
        let api = Api::start();
        let run = machine.run(
            api.give_to(
                with_secrets(&machine, "service_at_once").env("MELODIUM_COMPOSE_DEBUG", "true"),
            ),
            Duration::from_secs(60),
        );
        assert!(run.output.contains("SERVICE-BROKE"));
        let (path, body, _) = api.requests().pop().unwrap();
        assert_eq!(path, "/execution/run/launched");
        assert!(body.contains("SERVICE-BROKE"), "{body}");
        assert_masked(&run, &api);
        machine.assert_nothing_left();
    }

    /// Two workers requested at the same time have each their project, named as Compose accepts,
    /// after the one the user gives.
    fn workers_starting_together_are_apart() {
        for (prefix, expected) in [(None, "melodium-"), (Some("My.Project"), "my-project-")] {
            let machine = Machine::new("together");
            let mut command = machine.command("together");
            if let Some(prefix) = prefix {
                command.env("COMPOSE_PROJECT_NAME", prefix);
            }
            let run = machine.run(&mut command, Duration::from_secs(60));
            assert!(run.status.success(), "{}", run.status);
            assert!(run.output.contains("debug: first: FIRST-RAN"));
            assert!(run.output.contains("debug: second: SECOND-RAN"));

            let projects = machine.projects();
            assert_eq!(projects.len(), 2);
            assert_ne!(projects[0], projects[1]);
            for project in projects {
                assert!(project.starts_with(expected), "{project}");
                assert!(
                    project
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-".contains(c)),
                    "{project}"
                );
            }
            machine.assert_nothing_left();
        }
    }

    /// Runs `entrypoint`, sending SIGTERM `signals` times once its worker has been up for a while.
    fn interrupted(machine: &Machine, entrypoint: &str, signals: usize) -> Run {
        let mut command = with_secrets(machine, entrypoint);
        let ports = machine.directory.join("ports");
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let pid: u32 = receiver.recv().unwrap();
            while std::fs::read_dir(&ports).map_or(true, |mut ports| ports.next().is_none()) {
                std::thread::sleep(Duration::from_millis(50));
            }
            std::thread::sleep(Duration::from_secs(3));
            for _ in 0..signals {
                let _ = tester::signal(pid, tester::SIGTERM);
                std::thread::sleep(Duration::from_millis(300));
            }
        });
        machine.run_then(&mut command, Duration::from_secs(60), |pid| {
            sender.send(pid).unwrap()
        })
    }

    /// Interrupted once, the engine stops at the end of its grace period, the step still running.
    fn interrupted_worker_leaves_nothing() {
        let machine = Machine::new("interrupted");
        let run = interrupted(&machine, "service_long", 1);
        assert_eq!(run.status.code(), Some(143));
        machine.assert_nothing_left();
    }

    /// Interrupted twice, the engine stops at once: what it started is still removed.
    fn stopped_worker_leaves_nothing() {
        let machine = Machine::new("stopped");
        let run = interrupted(&machine, "service_long", 2);
        assert_eq!(run.status.code(), Some(143));
        machine.assert_nothing_left();
    }

    /// Two workers declaring a volume of the same name each have theirs, and none is left.
    fn volumes_belong_to_one_worker() {
        let machine = Machine::new("volumes");
        let run = machine.run(&mut machine.command("volumes"), Duration::from_secs(60));
        assert!(run.status.success(), "{}", run.status);
        assert!(run.output.contains("debug: one: ONE-RAN"));
        assert!(run.output.contains("debug: two: TWO-RAN"));

        let specifications = machine.list("specifications");
        assert_eq!(specifications.len(), 2, "one project per worker");
        for (_, specification) in specifications {
            let specification: serde_yaml::Value = serde_yaml::from_str(&specification).unwrap();
            // Without a name of its own nor being external, it is named after the project.
            let volumes = specification["volumes"].as_mapping().unwrap();
            assert_eq!(volumes.len(), 1);
            let options = &volumes["volume-custom-data"];
            assert!(options["name"].is_null() && options["external"].is_null());
            let (_, container) = specification["services"]
                .as_mapping()
                .unwrap()
                .iter()
                .find(|(name, _)| name.as_str().unwrap().ends_with("-ci"))
                .unwrap();
            let mount = &container["volumes"][0];
            assert_eq!(mount["source"], "volume-custom-data");
            assert_eq!(mount["target"], "/mnt/data");
        }
        machine.assert_nothing_left();
    }
}
