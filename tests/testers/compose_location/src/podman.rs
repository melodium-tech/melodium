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
//! - `ports/<name>`: port given to a container;
//! - `pids/<name>`: process running a container;
//! - `networks/<name>`.
//!
//! Everything is killed once a file named `stop` is there.

use serde_yaml::Value;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{exit, Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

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
        ["exec", args @ ..] => exec(args),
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
        other => {
            eprintln!("Error: the stand-in does not know compose {other:?}");
            exit(125)
        }
    }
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

fn up(project: &str) -> ! {
    let mut specification = String::new();
    std::io::stdin()
        .read_to_string(&mut specification)
        .expect("no specification");
    let specification: Value = serde_yaml::from_str(&specification).expect("not YAML");

    write_state(&format!("networks/{project}_default"), "");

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
        let child = command
            .args(arguments)
            .stdin(Stdio::null())
            .spawn()
            .expect("container not started");
        write_state(&format!("pids/{name}"), &child.id().to_string());
        write_state(&format!("containers/{name}"), "running");
        running.push((name, child));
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
                write_state(&format!("containers/{name}"), &code.to_string());
                if *name == worker {
                    exit_code = code;
                }
                stopping.get_or_insert_with(Instant::now);
                false
            }
            None => true,
        });
        if let Some(since) = stopping {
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
        write_state(&format!("containers/{name}"), "143");
    }
    exit(exit_code)
}

fn exit_code_of(status: std::process::ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}
