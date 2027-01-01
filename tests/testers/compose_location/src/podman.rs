//! Stand-in for `podman`, started in its place through the `PATH` of `melodium`.
//!
//! `podman compose up` runs the services it is given as processes of this machine: the worker is
//! a real `melodium dist`, service containers run their command, and executor containers only
//! exist, `podman exec` running commands on this machine. As with `--abort-on-container-exit`,
//! everything stops once one of them ends, and the exit code is the one of the worker. Their
//! output is the one of `podman compose`, so a worker freezes if nobody reads it.
//!
//! What exists is kept as files in the directory given by `FAKE_PODMAN_STATE`:
//! - `calls`: arguments of each call, one call per line;
//! - `containers/<name>`: state of a container, `running` or its exit code;
//! - `finished/<name>`: when it ended;
//! - `logs/<name>`: output of a service container;
//! - `ports/<name>`: port given to a container;
//! - `pids/<name>`: process running a container;
//! - `projects/<name>`: containers of a project, one per line;
//! - `networks/<name>`;
//! - `specifications/<project>`: what `compose up` was given, kept after the end;
//! - `volumes/<name>`: those of the specification, named after the project, and an anonymous one
//!   per container, as the image of `postgres` asks for, named after the container.
//!
//! Everything is killed once a file named `stop` is there.

use serde_yaml::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{exit, Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn state(path: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("FAKE_PODMAN_STATE").unwrap()).join(path)
}

fn write_state(path: &str, content: &str) {
    let path = state(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    // Renamed into place, so that it is never read half written.
    let partial = path.with_extension(format!("partial{}", std::process::id()));
    std::fs::write(&partial, content).unwrap();
    std::fs::rename(&partial, &path).unwrap();
}

fn read_state(path: &str) -> Option<String> {
    std::fs::read_to_string(state(path)).ok()
}

/// Runs as `podman`, with the arguments of this process.
pub fn main() -> ! {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(state("calls"))
        .unwrap()
        .write_all(format!("{}\n", args.join(" ")).as_bytes())
        .unwrap();

    let args: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|arg| *arg != "--remote")
        .collect();
    match args.as_slice() {
        ["version"] => exit(0),
        ["info", ..] => {
            println!("/run/podman/podman.sock");
            exit(0)
        }
        ["compose", args @ ..] => compose(args),
        ["inspect", "--format", format, name] => inspect(format, name),
        ["port", name, _] => match read_state(&format!("ports/{name}")) {
            Some(port) => {
                println!("0.0.0.0:{port}");
                exit(0)
            }
            None => unknown(name),
        },
        ["wait", name] => loop {
            match read_state(&format!("containers/{name}")).as_deref() {
                Some("running") => sleep(Duration::from_millis(50)),
                Some(code) => {
                    println!("{code}");
                    exit(0)
                }
                None => unknown(name),
            }
        },
        ["logs", "--tail", lines, name] => {
            let Some(logs) = read_state(&format!("logs/{name}")) else {
                unknown(name)
            };
            let logs: Vec<&str> = logs.lines().collect();
            for line in &logs[logs.len().saturating_sub(lines.parse().unwrap())..] {
                // Where the container printed it, most lines being on the standard output.
                if line.contains("BROKE") {
                    eprintln!("{line}");
                } else {
                    println!("{line}");
                }
            }
            exit(0)
        }
        ["exec", args @ ..] => exec(args),
        ["rm", "--force", "--volumes", names @ ..] => {
            for name in names {
                remove_container(name);
                remove_state(&format!("volumes/{}", anonymous(name)));
            }
            exit(0)
        }
        other => {
            eprintln!("Error: the stand-in does not know {other:?}");
            exit(125)
        }
    }
}

fn unknown(name: &str) -> ! {
    eprintln!("Error: no such container {name}");
    exit(125)
}

fn inspect(format: &str, name: &str) -> ! {
    let Some(container) = read_state(&format!("containers/{name}")) else {
        unknown(name)
    };
    match format.replace(' ', "").as_str() {
        "{{.State.Running}}" => println!("{}", container == "running"),
        "{{json.State}}" => println!(
            r#"{{"Status":"exited","Running":{},"ExitCode":{},"FinishedAt":"{}"}}"#,
            container == "running",
            container.parse().unwrap_or(0),
            read_state(&format!("finished/{name}"))
                .unwrap_or_else(|| "0001-01-01T00:00:00Z".to_string())
        ),
        other => {
            eprintln!("Error: the stand-in does not know the format {other}");
            exit(125)
        }
    }
    exit(0)
}

/// Runs a command on this machine, as if in a container.
fn exec(args: &[&str]) -> ! {
    let mut args = args.iter();
    let mut command = None;
    while let Some(arg) = args.next() {
        match *arg {
            // The value of the variable is the one this process has, or follows its name.
            "--env" => {
                args.next();
            }
            option if option.starts_with("--") => {}
            _container => {
                let program = args.next().expect("no command");
                command = Some(Command::new(program));
                break;
            }
        }
    }
    let status = command.expect("no container").args(args).status();
    exit(status.ok().and_then(|status| status.code()).unwrap_or(127))
}

fn compose(args: &[&str]) -> ! {
    let mut project = None;
    let mut action = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "-f" => {
                args.next();
            }
            "--project-name" => project = args.next().map(|name| name.to_string()),
            arg => {
                action = Some(arg);
                break;
            }
        }
    }
    // As Compose does, with the lowercased name of the current folder as last choice.
    let project = project
        .or_else(|| std::env::var("COMPOSE_PROJECT_NAME").ok())
        .unwrap_or_else(|| {
            let folder = std::env::current_dir().unwrap();
            folder.file_name().unwrap().to_string_lossy().to_lowercase()
        });
    match action {
        Some("up") => up(&project),
        Some("down") => down(&project, &args.copied().collect::<Vec<_>>()),
        other => {
            eprintln!("Error: the stand-in does not know compose {other:?}");
            exit(125)
        }
    }
}

/// Records that the container `name` ended.
fn write_end(name: &str, code: i32) {
    write_state(&format!("finished/{name}"), &now());
    write_state(&format!("containers/{name}"), &code.to_string());
}

/// The current time, as executors write it.
fn now() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let (days, seconds) = (now.as_secs() / 86_400, now.as_secs() % 86_400);
    // Days to a date of the Gregorian calendar, years starting in March.
    let days = days + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let (day, month) = (
        day - (153 * month + 2) / 5 + 1,
        if month < 10 { month + 3 } else { month - 9 },
    );
    format!(
        "{:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:09}Z",
        year + era * 400 + u64::from(month <= 2),
        seconds / 3_600,
        seconds / 60 % 60,
        seconds % 60,
        now.subsec_nanos()
    )
}

/// Copies what a container prints to its logs and to the output of Compose.
fn log(name: &str, output: impl Read + Send + 'static) {
    std::fs::create_dir_all(state("logs")).unwrap();
    let mut logs = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(state(&format!("logs/{name}")))
        .unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            let line = format!("{line}\n");
            let _ = logs.write_all(line.as_bytes());
            let _ = std::io::stdout().write_all(line.as_bytes());
        }
    });
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_sequence()
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Writes `FAKE_PODMAN_NOISE` bytes on `output`, as a container printing a lot.
fn noise(mut output: impl Write + Send + 'static) {
    let bytes = std::env::var("FAKE_PODMAN_NOISE")
        .ok()
        .and_then(|bytes| bytes.parse().ok())
        .unwrap_or(0);
    std::thread::spawn(move || {
        let line = format!("{}\n", "n".repeat(99));
        for _ in 0..bytes / line.len() {
            if output.write_all(line.as_bytes()).is_err() {
                break;
            }
        }
    });
}

/// Forwards connections to `port` slowly, giving the port to connect to. What is on its way is
/// lost when this process ends, as the network of a container goes away with it.
fn forward(port: String) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let public = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for client in listener.incoming().flatten() {
            // The worker may not listen yet.
            let worker = loop {
                match TcpStream::connect(format!("127.0.0.1:{port}")) {
                    Ok(worker) => break worker,
                    Err(_) => sleep(Duration::from_millis(20)),
                }
            };
            let (to_worker, to_client) = (worker.try_clone().unwrap(), client.try_clone().unwrap());
            std::thread::spawn(move || copy(client, to_worker));
            std::thread::spawn(move || copy(worker, to_client));
        }
    });
    public
}

/// Copies `from` to `to` at 3 MB/s at most.
fn copy(mut from: TcpStream, mut to: TcpStream) {
    let mut buffer = [0; 32 * 1024];
    while let Ok(read @ 1..) = from.read(&mut buffer) {
        if to.write_all(&buffer[..read]).is_err() {
            break;
        }
        if read > 1024 {
            sleep(Duration::from_millis(10));
        }
    }
    let _ = to.shutdown(Shutdown::Write);
}

fn specification() -> Value {
    let mut specification = String::new();
    std::io::stdin()
        .read_to_string(&mut specification)
        .expect("no specification");
    serde_yaml::from_str(&specification).expect("not YAML")
}

fn remove_state(path: &str) {
    let _ = std::fs::remove_file(state(path));
}

/// Name of the anonymous volume of the container `name`.
fn anonymous(name: &str) -> String {
    format!("anonymous-of-{name}")
}

/// Stops the container `name` and removes it, its anonymous volume being left.
fn remove_container(name: &str) {
    // Those without a process do nothing.
    if let Some(pid) = read_state(&format!("pids/{name}")) {
        let pid = pid.parse().unwrap();
        let start = Instant::now();
        // Fails once the process does not exist anymore.
        while tester::signal(pid, 0).is_ok() {
            let signal = if start.elapsed() > Duration::from_secs(10) {
                9
            } else {
                tester::SIGTERM
            };
            let _ = tester::signal(pid, signal);
            sleep(Duration::from_millis(100));
        }
    }
    for kind in ["containers", "finished", "ports", "pids"] {
        remove_state(&format!("{kind}/{name}"));
    }
}

/// Removes the containers of `project`, then what it has, volumes being kept unless asked for.
fn down(project: &str, args: &[&str]) -> ! {
    specification();
    let containers = read_state(&format!("projects/{project}")).unwrap_or_default();
    containers.lines().for_each(remove_container);
    if args.contains(&"--volumes") {
        for volume in std::fs::read_dir(state("volumes")).into_iter().flatten() {
            let volume = volume.unwrap().file_name().to_string_lossy().to_string();
            if volume.starts_with(&format!("{project}_")) {
                remove_state(&format!("volumes/{volume}"));
            }
        }
    }
    remove_state(&format!("networks/{project}_default"));
    remove_state(&format!("projects/{project}"));
    exit(0)
}

fn up(project: &str) -> ! {
    let specification = specification();

    // Compose removes what the project has, the containers of another worker included. Here the
    // worker coming last is the one which fails.
    if read_state(&format!("projects/{project}")).is_some() {
        eprintln!("Error: project {project} is already used by another worker");
        exit(1)
    }
    let containers: Vec<&str> = specification["services"]
        .as_mapping()
        .expect("no service")
        .keys()
        .filter_map(Value::as_str)
        .collect();
    write_state(&format!("projects/{project}"), &containers.join("\n"));
    write_state(&format!("networks/{project}_default"), "");
    write_state(
        &format!("specifications/{project}"),
        &serde_yaml::to_string(&specification).unwrap(),
    );
    for volume in specification["volumes"].as_mapping().into_iter().flatten() {
        write_state(
            &format!("volumes/{project}_{}", volume.0.as_str().unwrap()),
            "",
        );
    }
    for name in containers {
        write_state(&format!("volumes/{}", anonymous(name)), "");
    }

    noise(std::io::stdout());
    noise(std::io::stderr());

    let mut idle = Vec::new();
    let mut running: Vec<(String, Child)> = Vec::new();
    let mut worker = String::new();
    for (name, service) in specification["services"].as_mapping().expect("no service") {
        let name = name.as_str().unwrap().to_string();
        let mut arguments = strings(&service["command"]);
        let mut command;
        if name.ends_with("-melodium") {
            let port = TcpListener::bind("127.0.0.1:0")
                .and_then(|listener| listener.local_addr())
                .unwrap()
                .port()
                .to_string();
            let public = if std::env::var_os("FAKE_PODMAN_SLOW_NETWORK").is_some() {
                forward(port.clone()).to_string()
            } else {
                port.clone()
            };
            write_state(&format!("ports/{name}"), &public);
            let option = arguments.iter().position(|arg| arg == "--port").unwrap();
            arguments[option + 1] = port;
            command = Command::new("melodium");
            worker = name.clone();
        } else if arguments.is_empty() {
            write_state(&format!("containers/{name}"), "running");
            idle.push(name);
            continue;
        } else {
            command = Command::new(arguments.remove(0));
        }
        for (variable, value) in service["environment"].as_mapping().into_iter().flatten() {
            command.env(
                variable.as_str().unwrap(),
                value.as_str().unwrap_or_default(),
            );
        }
        command.args(arguments).stdin(Stdio::null());
        let service = name != worker;
        if service {
            command.stdout(Stdio::piped()).stderr(Stdio::piped());
        }
        let mut child = command.spawn().expect("container not started");
        if service {
            log(&name, child.stdout.take().unwrap());
            log(&name, child.stderr.take().unwrap());
        }
        write_state(&format!("pids/{name}"), &child.id().to_string());
        write_state(&format!("containers/{name}"), "running");
        running.push((name, child));

        // The worker, which comes last, is not started if a service has already ended.
        if service {
            sleep(Duration::from_millis(300));
            let (_, child) = running.last_mut().unwrap();
            if child.try_wait().unwrap().is_some() {
                break;
            }
        }
    }

    // Runs until one ends, then stops the others.
    let mut stopping: Option<Instant> = None;
    let mut exit_code = 0;
    while !running.is_empty() {
        if state("stop").exists() {
            running.iter_mut().for_each(|(_, child)| drop(child.kill()));
        }
        running.retain_mut(|(name, child)| match child.try_wait().unwrap() {
            Some(status) => {
                // As containers ended by a signal.
                let code = exit_code_of(status);
                write_end(name, code);
                if *name == worker {
                    exit_code = code;
                }
                stopping.get_or_insert_with(Instant::now);
                false
            }
            None => true,
        });
        // As podman-compose, which waits for a second first.
        if let Some(since) = stopping.filter(|since| since.elapsed() > Duration::from_secs(1)) {
            for (_, child) in &mut running {
                if since.elapsed() > Duration::from_secs(8) {
                    let _ = child.kill();
                } else {
                    let _ = tester::signal(child.id(), tester::SIGTERM);
                }
            }
        }
        sleep(Duration::from_millis(100));
    }
    for name in idle {
        write_end(&name, 143);
    }
    exit(exit_code)
}

fn exit_code_of(status: std::process::ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}
