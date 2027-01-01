use crate::api::{Access, Arch, ModeRequest, OsFamily, Request, System};
#[cfg(feature = "real")]
use async_process::{Child, Command};
use compose_spec::{
    service::{
        ports::{Protocol, Range, ShortPort, ShortRanges},
        volumes::{
            self,
            mount::{Bind, BindOptions, Common, Volume},
            HostPath, Mount,
        },
        AbsolutePath, Hostname, /*Cpus,*/ Image,
    },
    Compose, Identifier, ListOrMap, Map, MapKey, Service, /*Value,*/
};
use core::{
    net::{Ipv4Addr /*Ipv6Addr, SocketAddr*/},
    time::Duration,
};
use futures::AsyncWriteExt;
#[cfg(feature = "real")]
use futures::{AsyncRead, AsyncReadExt};
#[cfg(feature = "real")]
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};
use std::{fmt::Display, process::Stdio, sync::OnceLock};
use uuid::Uuid;
#[cfg(feature = "real")]
use zeroize::Zeroizing;

static IMAGES_PULL_SOURCE: OnceLock<String> = OnceLock::new();

/// Gives the output of `future`, or none if it takes longer than `duration`.
#[cfg(feature = "real")]
async fn within<T>(duration: Duration, future: impl std::future::Future<Output = T>) -> Option<T> {
    smol::future::or(async { Some(future.await) }, async {
        smol::Timer::after(duration).await;
        None
    })
    .await
}

/// Grace period for the initial `podman`/`docker` detection and socket-lookup calls.
/// Without this, an unresponsive container engine daemon (stuck service, hung
/// pull already in progress from another process, etc.) leaves `compose()` - and
/// therefore the whole distributed run - blocked forever with no way to notice or
/// recover, since these are the very first subprocess calls this function makes,
/// before anything else has a chance to run. Overridable through
/// `MELODIUM_COMPOSE_DETECTION_TIMEOUT_SECS`, mainly so tests can exercise this
/// without waiting a full 30s.
#[cfg(feature = "real")]
fn detection_timeout() -> Duration {
    static TIMEOUT: OnceLock<Duration> = OnceLock::new();
    *TIMEOUT.get_or_init(|| {
        std::env::var("MELODIUM_COMPOSE_DETECTION_TIMEOUT_SECS")
            .ok()
            .and_then(|value| value.parse().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(30))
    })
}

/// Time given to Compose to tear down once the container of the worker has ended.
#[cfg(feature = "real")]
const TEARDOWN_TIMEOUT: Duration = Duration::from_secs(10);

/// Time given to the outputs of Compose to end once it has ended itself: a process it started may
/// still hold them.
#[cfg(feature = "real")]
const OUTPUT_TIMEOUT: Duration = Duration::from_secs(2);

/// Lines kept of each output of Compose, and the bytes kept of each line.
#[cfg(feature = "real")]
const KEPT_LINES: usize = 200;
#[cfg(feature = "real")]
const KEPT_LINE_BYTES: usize = 4096;

/// Time given to Compose to remove what it created for a worker.
#[cfg(feature = "real")]
const REMOVAL_TIMEOUT: Duration = Duration::from_secs(60);

/// Lines displayed of a container that ended by itself.
#[cfg(feature = "real")]
const ENDED_CONTAINER_LINES: &str = "20";

/// Time between the end of a container and the stop of the others: Compose reacts in that time at
/// most, so those ending within it did so by themselves.
#[cfg(feature = "real")]
const ABORT_DELAY: chrono::TimeDelta = chrono::TimeDelta::seconds(1);

/// Masks the values of secrets in a text: containers receive some, and may print them.
#[cfg(feature = "real")]
pub type Masker = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// An output of Compose, read until its end whatever happens to the rest, as Compose and the
/// worker writing through it freeze once nobody reads it. Only the last lines are kept.
#[cfg(feature = "real")]
struct Output {
    lines: Arc<Mutex<VecDeque<String>>>,
    masker: Masker,
    /// Closed at the end of the output.
    ended: async_channel::Receiver<()>,
}

#[cfg(feature = "real")]
impl Output {
    /// Reads `output` in a task of its own, printing its lines after `name` if `print` is set.
    fn follow(
        name: &'static str,
        output: Option<impl AsyncRead + Send + Unpin + 'static>,
        print: bool,
        masker: Masker,
    ) -> Self {
        let lines = Arc::new(Mutex::new(VecDeque::with_capacity(KEPT_LINES)));
        let (ending, ended) = async_channel::bounded(1);
        if let Some(output) = output {
            let lines = Arc::clone(&lines);
            let masker = Arc::clone(&masker);
            smol::spawn(async move {
                let _ending = ending;
                read_lines(output, |line| {
                    if print {
                        eprintln!("{name}: {}", masker(&line));
                    }
                    let mut lines = lines.lock().unwrap();
                    if lines.len() == KEPT_LINES {
                        lines.pop_front();
                    }
                    lines.push_back(line);
                })
                .await;
            })
            .detach();
        }
        Self {
            lines,
            masker,
            ended,
        }
    }

    /// Gives the last lines of the output, once it has ended or after `OUTPUT_TIMEOUT`.
    async fn last_lines(&self) -> Vec<String> {
        within(OUTPUT_TIMEOUT, self.ended.recv()).await;
        let lines = self.lines.lock().unwrap();
        lines.iter().map(|line| (self.masker)(line)).collect()
    }
}

/// Gives each line of `output` to `each` until its end, cut after `KEPT_LINE_BYTES`.
#[cfg(feature = "real")]
async fn read_lines(mut output: impl AsyncRead + Unpin, mut each: impl FnMut(String)) {
    let mut buffer = vec![0; 8192];
    let mut line = Vec::new();
    let mut give = |line: &mut Vec<u8>| {
        let text = String::from_utf8_lossy(line).trim_end().to_string();
        line.clear();
        if !text.is_empty() {
            each(text);
        }
    };
    loop {
        // No bytes mean the end of the output.
        let read = match output.read(&mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(read) => read,
        };
        for part in buffer[..read].split_inclusive(|byte| *byte == b'\n') {
            let room = KEPT_LINE_BYTES.saturating_sub(line.len());
            line.extend_from_slice(&part[..part.len().min(room)]);
            if part.ends_with(b"\n") {
                give(&mut line);
            }
        }
    }
    give(&mut line);
}

/// Project of the worker whose run is `id`, which Compose prefixes names with.
///
/// Each worker has its own: Compose removes and recreates what a project already has, so workers
/// starting together in the same one break one another. `prefix` comes from
/// `COMPOSE_PROJECT_NAME`, and its characters Compose does not accept become `-`.
#[cfg(any(feature = "real", test))]
fn project_name(prefix: Option<&str>, id: &Uuid) -> String {
    let prefix = prefix.unwrap_or_default().to_lowercase().replace(
        |c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-',
        "-",
    );
    match prefix.trim_start_matches(['_', '-']) {
        "" => format!("melodium-{id}"),
        prefix => format!("{prefix}-{id}"),
    }
}

/// What Compose creates for a worker: its containers, their network and their volumes.
///
/// Removed with `remove`, or when dropped, as happens when the engine is stopped.
#[cfg(feature = "real")]
struct Deployment {
    executor: Executor,
    project: String,
    /// Names of the containers, those depending on others first.
    containers: Vec<String>,
    /// What is given to Compose, for it to know what to remove. Contains the values of secrets.
    specification: Zeroizing<String>,
    /// Group of the processes of `compose up`, while it is there.
    up: Option<u32>,
    removed: bool,
}

#[cfg(feature = "real")]
impl Deployment {
    /// Command running Compose on this project.
    fn compose(&self, args: &[&str]) -> std::process::Command {
        let mut command = std::process::Command::new(self.executor.to_string());
        command
            .args(["compose", "-f", "-", "--project-name", &self.project])
            .args(args)
            .env("COMPOSE_ANSI", "never");
        // On its own, as an interruption from the terminal reaches every process of the group:
        // the worker gets the same grace period as the engine.
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        command
    }

    /// Starts Compose with the specification, to create everything.
    fn up(&mut self, worker: &str) -> std::io::Result<Child> {
        let mut command = Command::from(self.compose(&[
            "up",
            "--quiet-pull",
            "--abort-on-container-exit",
            "--no-color",
            "--force-recreate",
            "--exit-code-from",
            worker,
        ]));
        // Inputs and outputs set before the conversion are not kept.
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        self.up = Some(child.id());
        Ok(child)
    }

    /// Ends `compose up` if it is still there: the executor only runs Compose, which would go on
    /// without it.
    fn end_up(&mut self) {
        if let Some(_group) = self.up.take() {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            unsafe {
                libc::killpg(_group as i32, libc::SIGTERM);
            }
        }
    }

    /// Removes everything, telling why if it cannot be.
    async fn remove(mut self) -> Result<(), String> {
        self.end_up();
        let down = async {
            // Anonymous volumes, such as the one of the `postgres` image, belong to no project:
            // only removing their container with them does it. What fails here is left to Compose.
            let _ = Command::new(self.executor.to_string())
                .args(["rm", "--force", "--volumes"])
                .args(&self.containers)
                .stdin(Stdio::null())
                .kill_on_drop(true)
                .output()
                .await;
            let mut child = Command::from(self.compose(&["down", "--volumes"]))
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|err| err.to_string())?;
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(self.specification.as_bytes()).await;
                let _ = stdin.close().await;
            }
            let output = child.output().await.map_err(|err| err.to_string())?;
            if output.status.success() {
                Ok(())
            } else {
                Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
            }
        };
        let result = within(REMOVAL_TIMEOUT, down).await.unwrap_or_else(|| {
            Err(format!(
                "not done within {} seconds",
                REMOVAL_TIMEOUT.as_secs()
            ))
        });
        self.removed = true;
        result.map_err(|err| {
            format!(
                "what Compose created for project '{}' could not be removed: {err}",
                self.project
            )
        })
    }
}

#[cfg(feature = "real")]
impl Drop for Deployment {
    /// Leaves the removal to a process that outlives this one, which may be exiting.
    fn drop(&mut self) {
        if self.removed {
            return;
        }
        self.end_up();
        // Same commands as `remove`, one after the other.
        #[cfg(unix)]
        let mut command = {
            use std::os::unix::process::CommandExt;
            let mut command = std::process::Command::new("/bin/sh");
            command
                .args([
                    "-c",
                    r#"executor=$1 project=$2; shift 2
                    "$executor" rm --force --volumes "$@" < /dev/null
                    exec "$executor" compose -f - --project-name "$project" down --volumes"#,
                    "sh",
                    &self.executor.to_string(),
                    &self.project,
                ])
                .args(&self.containers)
                .env("COMPOSE_ANSI", "never")
                .process_group(0);
            command
        };
        #[cfg(not(unix))]
        let mut command = self.compose(&["down", "--volumes"]);
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = child {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = std::io::Write::write_all(&mut stdin, self.specification.as_bytes());
            }
        }
    }
}

/// A container beside the one of the worker.
#[cfg(feature = "real")]
struct Companion {
    /// What it is, with the name the program gives it.
    description: String,
    /// Name of its container.
    container: String,
}

/// A container that ended by itself, stopping the worker.
#[cfg(feature = "real")]
#[derive(Debug)]
pub struct EndedContainer {
    /// Which one, and its exit code.
    pub summary: String,
    /// Its last lines, without the values of secrets.
    pub last_lines: Vec<String>,
}

/// State of a container, as executors give it.
#[cfg(feature = "real")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ContainerState {
    running: bool,
    exit_code: i64,
    finished_at: String,
}

/// A worker started by Compose.
#[cfg(feature = "real")]
pub struct Worker {
    executor: Executor,
    /// Name of the container of the worker.
    container: String,
    companions: Vec<Companion>,
    child: Child,
    masker: Masker,
    deployment: Deployment,
}

#[cfg(feature = "real")]
impl Worker {
    /// Waits for Compose to end, for as long as the worker lives.
    ///
    /// Once the container of the worker has ended, Compose stops the others and ends by itself.
    /// Gives none if it did not within `TEARDOWN_TIMEOUT`.
    pub async fn ended(&mut self) -> Option<std::io::Result<std::process::ExitStatus>> {
        let teardown = async {
            container_ended(&self.executor, &self.container).await;
            smol::Timer::after(TEARDOWN_TIMEOUT).await;
            None
        };
        let status = smol::future::or(async { Some(self.child.status().await) }, teardown).await;
        if status.is_some() {
            self.deployment.up = None;
        }
        status
    }

    /// Removes the containers of the worker, their network and their volumes, telling why if they cannot be.
    pub async fn remove(self) -> Result<(), String> {
        self.deployment.remove().await
    }

    /// Gives the containers whose end stopped the worker, once Compose has ended.
    ///
    /// Compose stops everything when one container ends. Those it stops also have an exit code,
    /// often 143 or 137 but not always, so what tells them apart is that they end later.
    pub async fn ended_by_themselves(&self) -> Vec<EndedContainer> {
        let worker = self.finished(&self.container).await;
        let finished =
            futures::future::join_all(self.companions.iter().map(|companion| async move {
                let (at, code) = self.finished(&companion.container).await?;
                Some((companion, at, code))
            }))
            .await
            .into_iter()
            .flatten()
            .collect();

        let mut ended = Vec::new();
        for (companion, code) in stopping(worker.map(|(at, _)| at), finished) {
            ended.push(EndedContainer {
                summary: format!("{} exited with code {code}", companion.description),
                last_lines: self.last_lines(&companion.container).await,
            });
        }
        ended
    }

    /// Gives when `container` ended and its exit code, none if it has not or cannot be asked.
    async fn finished(
        &self,
        container: &str,
    ) -> Option<(chrono::DateTime<chrono::FixedOffset>, i64)> {
        let output = within(
            detection_timeout(),
            Command::new(self.executor.to_string())
                .args(["inspect", "--format", "{{json .State}}", container])
                .stdin(Stdio::null())
                .kill_on_drop(true)
                .output(),
        )
        .await?
        .ok()?;
        let state: ContainerState = serde_json::from_slice(&output.stdout).ok()?;
        let at = chrono::DateTime::parse_from_rfc3339(&state.finished_at).ok()?;
        (!state.running).then_some((at, state.exit_code))
    }

    /// Gives the last lines `container` printed, on both outputs in their order.
    async fn last_lines(&self, container: &str) -> Vec<String> {
        let Ok((reader, writer)) = std::io::pipe() else {
            return Vec::new();
        };
        let Ok(errors) = writer.try_clone() else {
            return Vec::new();
        };
        // The command holds the writing ends: the output only ends once it is dropped.
        let child = Command::new(self.executor.to_string())
            .args(["logs", "--tail", ENDED_CONTAINER_LINES, container])
            .stdin(Stdio::null())
            .stdout(writer)
            .stderr(errors)
            .kill_on_drop(true)
            .spawn();
        let Ok(_child) = child else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        within(
            detection_timeout(),
            read_lines(smol::Unblock::new(reader), |line| {
                lines.push((self.masker)(&line))
            }),
        )
        .await;
        lines
    }
}

/// Among containers and when they `finished` with which code, gives those that stopped the
/// worker: the first to end if it was before the worker, and those failing at the same time.
#[cfg(any(feature = "real", test))]
fn stopping<C, T>(worker: Option<T>, mut finished: Vec<(C, T, i64)>) -> Vec<(C, i64)>
where
    T: Copy + Ord + std::ops::Add<chrono::TimeDelta, Output = T>,
{
    finished.sort_by_key(|(_, at, _)| *at);
    let Some(first) = finished.first().map(|(_, at, _)| *at) else {
        return Vec::new();
    };
    if worker.is_some_and(|worker| worker <= first) {
        return Vec::new();
    }
    finished
        .into_iter()
        .enumerate()
        .filter(|(index, (_, at, code))| {
            *index == 0 || (*at < first + ABORT_DELAY && ![0, 137, 143].contains(code))
        })
        .map(|(_, (container, _, code))| (container, code))
        .collect()
}

/// Waits for `container` to end.
#[cfg(feature = "real")]
async fn container_ended(executor: &Executor, container: &str) {
    // An executor may fail to answer for a while. A container it still does not know then is
    // no more.
    for _ in 0..5 {
        match Command::new(executor.to_string())
            .args(["wait", container])
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await
        {
            Ok(output) if output.status.success() => return,
            _ => smol::Timer::after(Duration::from_secs(2)).await,
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Executor {
    Podman,
    Docker,
}

impl Display for Executor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Executor::Podman => write!(f, "podman"),
            Executor::Docker => write!(f, "docker"),
        }
    }
}

/// Base of the official images run by the Compose location, also the Linux distribution they satisfy.
/// The tag of the image goes on with the executor (`alpine-podman`, `alpine-docker`), which Compose detects by itself.
const COMPOSE_IMAGE_BASE: &str = "alpine";

/// Editions of the engine in the official images run by the Compose location.
const COMPOSE_EDITIONS: [&str; 2] = ["standard", "container"];

/// Refuse the needs the Compose location cannot satisfy.
///
/// The engine runs in an Alpine-based container of the standard and container editions, so `linux` and `linux alpine`
/// (without version) and these editions (or none) are satisfied,
/// while any machine image, distribution, version, other family or other edition is not.
/// Only the architecture of the host is satisfied, for the worker and for each container giving one.
/// GPUs are not given to containers yet, so any GPU need is refused.
/// Secrets stored on api.melodium.tech, given to containers by name, are out of reach of Compose.
fn check_needs(request: &Request, host: Arch) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    match &request.system.0 {
        None => {}
        Some(System::Os(os))
            if os.family == OsFamily::Linux
                && os.distribution.as_deref().is_none_or(|distribution| distribution == COMPOSE_IMAGE_BASE)
                && os.version.is_none() => {}
        Some(System::Os(os)) => errors.push(format!(
            "Compose location cannot satisfy the operating system '{os}', only 'linux' or 'linux alpine'"
        )),
        Some(System::Image(image)) => errors.push(format!(
            "Compose location cannot satisfy the machine image '{image}'"
        )),
    }

    match request.edition.as_deref() {
        Some(edition) if !COMPOSE_EDITIONS.contains(&edition) => errors.push(format!(
            "Compose location cannot satisfy the edition '{edition}', only {}",
            COMPOSE_EDITIONS
                .map(|edition| format!("'{edition}'"))
                .join(" or ")
        )),
        _ => {}
    }

    let archs = request
        .arch
        .map(|arch| ("the worker".to_string(), arch))
        .into_iter()
        .chain(request.containers.iter().filter_map(|container| {
            container
                .arch
                .map(|arch| (format!("container '{}'", container.name), arch))
        }))
        .chain(request.service_containers.iter().filter_map(|container| {
            container
                .arch
                .map(|arch| (format!("service container '{}'", container.name), arch))
        }));
    for (who, arch) in archs {
        if arch != host {
            errors.push(format!(
                "Compose location cannot satisfy the architecture '{arch}' requested for {who}, only the host one '{host}'"
            ));
        }
    }

    let gpus = request
        .gpu
        .as_ref()
        .map(|gpu| ("the worker".to_string(), gpu))
        .into_iter()
        .chain(request.containers.iter().filter_map(|container| {
            container
                .gpu
                .as_ref()
                .map(|gpu| (format!("container '{}'", container.name), gpu))
        }))
        .chain(request.service_containers.iter().filter_map(|container| {
            container
                .gpu
                .as_ref()
                .map(|gpu| (format!("service container '{}'", container.name), gpu))
        }));
    for (who, gpu) in gpus {
        errors.push(format!(
            "Compose location cannot satisfy GPU needs yet, such as the {gpu} requested for {who}"
        ));
    }

    let stored_secrets = request
        .containers
        .iter()
        .filter(|container| container.pull_secret_name.is_some())
        .map(|container| format!("the pull secret of container '{}'", container.name))
        .chain(request.service_containers.iter().flat_map(|container| {
            container
                .pull_secret_name
                .iter()
                .map(|_| format!("the pull secret of service container '{}'", container.name))
                .chain(container.secret_env.keys().map(|variable| {
                    format!(
                        "variable '{variable}' of service container '{}'",
                        container.name
                    )
                }))
                .collect::<Vec<_>>()
        }));
    for what in stored_secrets {
        errors.push(format!(
            "Compose location cannot give secrets stored on api.melodium.tech, such as {what}"
        ));
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Hostname of a container named `name`: the characters a hostname cannot hold
/// (RFC 1123), such as `_`, become `-`, and leading or trailing `-` are removed.
/// Names that already are valid hostnames are kept as they are.
#[cfg(any(feature = "real", test))]
fn hostname(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

/// Path on the host of the socket `podman info` reports, the one compose binds into the runner.
///
/// A local client reports the path itself. A client talking to a service (`podman-remote`,
/// `CONTAINER_HOST`, an engine in a container with the socket mounted) reports the address the
/// service listens on, such as `unix:///run/user/1000/podman/podman.sock`: its path is on the
/// host of the service, where compose binds from. A service reached otherwise, such as through
/// `tcp://` or `ssh://`, has no socket compose can bind.
#[cfg(any(feature = "real", test))]
fn socket_path(executor: &Executor, reported: &str) -> Result<String, Vec<String>> {
    let reported = reported.trim();
    if reported.is_empty() {
        Err(vec![format!("{executor} did not report its socket")])
    } else if let Some(path) = reported.strip_prefix("unix://") {
        Ok(path.to_string())
    } else if reported.contains("://") {
        Err(vec![format!(
            "{executor} is reached at '{reported}': compose needs it on a local socket, to give that socket to the runner"
        )])
    } else {
        Ok(reported.to_string())
    }
}

/// Gives the service of an executor container, which idles so that executors exec commands into
/// it.
#[cfg(any(feature = "real", test))]
fn executor_service(
    short_id: &str,
    container: &crate::api::Container,
) -> Result<Service, Vec<String>> {
    let mut mounts = volumes::Volumes::new();
    for mount in &container.mounts {
        mounts.insert(
            Mount::Volume(Volume {
                source: Some(
                    Identifier::new(format!("volume-custom-{}", mount.name))
                        .map_err(|err| vec![err.to_string()])?,
                ),
                common: Common {
                    target: AbsolutePath::new(mount.mount_point.clone())
                        .map_err(|err| vec![err.to_string()])
                        .unwrap(),
                    read_only: false,
                    consistency: None,
                    extensions: [].into(),
                },
                volume: None,
            })
            .into(),
        );
    }

    Ok(Service {
        container_name: Some(
            Identifier::new(format!("{short_id}-container-custom-{}", container.name))
                .map_err(|err| vec![err.to_string()])?,
        ),
        hostname: Some(
            Hostname::new(hostname(&container.name)).map_err(|err| vec![err.to_string()])?,
        ),
        image: Some(Image::parse(container.image.clone()).map_err(|err| vec![err.to_string()])?),
        // The image's entrypoint is replaced, not only its command: an image whose entrypoint is
        // a program, such as `trivy` for Trivy images, would run it with the idle line as
        // arguments and stop at once, leaving nothing to exec into.
        entrypoint: Some(compose_spec::service::Command::List(vec![
            "/bin/sh".to_string(),
            "-c".to_string(),
            "trap : TERM INT; sleep 9999999999d & wait".to_string(),
        ])),
        /*cpus: Some(
            Cpus::new(container.cpu as f64 / 1000f64).map_err(|err| vec![err.to_string()])?,
        ),*/
        /*mem_limit: Some(compose_spec::service::ByteValue::Megabytes(
            container.memory as u64,
        )),*/
        /*storage_opt: [(
            MapKey::new("size").map_err(|err| vec![err.to_string()])?,
            Some(Value::parse(format!("{}M", container.storage))),
        )]
        .into(),*/
        volumes: mounts,
        ..Default::default()
    })
}

#[cfg(feature = "real")]
pub async fn compose(
    mut request: Request,
    masker: Masker,
) -> Result<(Access, Worker), Vec<String>> {
    use crate::reporting::REPORTS_ENABLED;

    check_needs(&request, Arch::host())?;

    let enable_reports = REPORTS_ENABLED.load(core::sync::atomic::Ordering::Relaxed);

    let enable_debug = std::env::var("MELODIUM_COMPOSE_DEBUG")
        .map(|val| val == "true")
        .unwrap_or(false);

    // An executor is usable when its client reaches a service: `version` exits with an error
    // otherwise, as a `podman` client with no service to talk to does.
    let mut executor = None;
    let mut unavailable = vec!["No executor available".to_string()];
    for candidate in [Executor::Podman, Executor::Docker] {
        match within(
            detection_timeout(),
            Command::new(candidate.to_string())
                .args(&["version"])
                .output(),
        )
        .await
        {
            Some(Ok(output)) if output.status.success() => {
                executor = Some(candidate);
                break;
            }
            Some(Ok(output)) => unavailable.push(format!(
                "`{candidate} version` failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )),
            Some(Err(err)) => unavailable.push(format!("{candidate} cannot be run: {err}")),
            None => unavailable.push(format!(
                "`{candidate} version` gave no answer within {} seconds",
                detection_timeout().as_secs()
            )),
        }
    }
    let executor = executor.ok_or(unavailable)?;

    // Docker has no `.Host` in its information: the query fails, and the socket is the default one.
    let socket = match within(
        detection_timeout(),
        Command::new(executor.to_string())
            .args(&["info", "--format", "{{ .Host.RemoteSocket.Path }}"])
            .output(),
    )
    .await
    {
        Some(Ok(output)) if output.status.success() => Some(socket_path(
            &executor,
            &String::from_utf8(output.stdout).map_err(|err| vec![err.to_string()])?,
        )?),
        Some(Ok(_)) => None,
        Some(Err(err)) => {
            return Err(vec![format!(
                "{executor} cannot be asked for its socket: {err}"
            )])
        }
        None => {
            return Err(vec![format!(
                "{executor} did not report its socket within {} seconds",
                detection_timeout().as_secs()
            )])
        }
    };

    if enable_debug {
        eprintln!("Socket: {socket:?}");
    }

    if request.id.is_none() {
        request.id = Some(Uuid::new_v4());
    }
    let short_id = format!("{1:.*}", 8, request.id.unwrap_or_default());

    let access_key = Uuid::new_v4();

    let volumes = request
        .volumes
        .iter()
        .map(|volume| {
            (
                Identifier::new(format!("volume-custom-{}", volume.name)).unwrap(),
                None,
            )
        })
        .collect();

    let mut containers = Vec::new();
    for container in &request.containers {
        containers.push(executor_service(&short_id, container)?);
    }

    for container in &request.service_containers {
        let mut mounts = volumes::Volumes::new();
        for mount in &container.mounts {
            mounts.insert(
                Mount::Volume(Volume {
                    source: Some(
                        Identifier::new(format!("volume-custom-{}", mount.name))
                            .map_err(|err| vec![err.to_string()])?,
                    ),
                    common: Common {
                        target: AbsolutePath::new(mount.mount_point.clone())
                            .map_err(|err| vec![err.to_string()])
                            .unwrap(),
                        read_only: false,
                        consistency: None,
                        extensions: [].into(),
                    },
                    volume: None,
                })
                .into(),
            );
        }

        let service = Service {
            container_name: Some(
                Identifier::new(format!("{short_id}-container-service-{}", container.name))
                    .map_err(|err| vec![err.to_string()])?,
            ),
            hostname: Some(
                Hostname::new(hostname(&container.name)).map_err(|err| vec![err.to_string()])?,
            ),
            image: Some(
                Image::parse(container.image.clone()).map_err(|err| vec![err.to_string()])?,
            ),
            environment: ListOrMap::Map(
                container
                    .env
                    .iter()
                    .map(|(name, value)| {
                        (
                            MapKey::new(name.clone()).unwrap(),
                            Some(value.clone().into()),
                        )
                    })
                    .collect(),
            ),
            command: container
                .command
                .as_ref()
                .map(|command| compose_spec::service::Command::List(command.clone())),
            /*cpus: Some(
                Cpus::new(container.cpu as f64 / 1000f64).map_err(|err| vec![err.to_string()])?,
            ),*/
            /*mem_limit: Some(compose_spec::service::ByteValue::Megabytes(
                container.memory as u64,
            )),*/
            /*storage_opt: [(
                MapKey::new("size").map_err(|err| vec![err.to_string()])?,
                Some(Value::parse(format!("{}M", container.storage))),
            )]
            .into(),*/
            volumes: mounts,
            ..Default::default()
        };
        containers.push(service);
    }

    let mut mounts = volumes::Volumes::new();
    if let Some(socket) = socket {
        mounts.insert(
            Mount::Bind(Bind {
                source: HostPath::new(socket.as_str())
                    .map_err(|err| vec![format!("Socket '{socket}' cannot be mounted: {err}")])?,
                common: Common {
                    target: AbsolutePath::new(match executor {
                        Executor::Podman => "/run/podman/podman.sock",
                        Executor::Docker => "/var/run/docker.sock",
                    })
                    .map_err(|err| vec![err.to_string()])?,
                    read_only: false,
                    consistency: None,
                    extensions: [].into(),
                },
                bind: Some(BindOptions {
                    selinux: Some(volumes::SELinux::Shared),
                    ..Default::default()
                }),
            })
            .into(),
        );
    } else if executor == Executor::Docker {
        mounts.insert(
            Mount::Bind(Bind {
                source: HostPath::new("/var/run/docker.sock")
                    .map_err(|err| vec![err.to_string()])?,
                common: Common {
                    target: AbsolutePath::new("/var/run/docker.sock")
                        .map_err(|err| vec![err.to_string()])?,
                    read_only: false,
                    consistency: None,
                    extensions: [].into(),
                },
                bind: Some(BindOptions {
                    selinux: Some(volumes::SELinux::Shared),
                    ..Default::default()
                }),
            })
            .into(),
        );
    }
    let bind_ip = if executor == Executor::Docker {
        if let Ok(sockets) = smol::net::resolve(("docker", 0)).await {
            if let Some(socket) = sockets.into_iter().next() {
                if enable_debug {
                    eprintln!("Docker socket: {socket:?}");
                }
                socket.ip()
            } else {
                Ipv4Addr::LOCALHOST.into()
            }
        } else {
            Ipv4Addr::LOCALHOST.into()
        }
    } else {
        Ipv4Addr::LOCALHOST.into()
    };

    for volume in &request.volumes {
        mounts.insert(
            Mount::Volume(Volume {
                source: Some(Identifier::new(format!("volume-custom-{}", volume.name)).unwrap()),
                common: Common {
                    target: AbsolutePath::new(format!("/media/{}", volume.name))
                        .map_err(|err| vec![err.to_string()])?,
                    read_only: false,
                    consistency: None,
                    extensions: [].into(),
                },
                volume: None,
            })
            .into(),
        );
    }

    let mut environment = Map::new();
    environment.insert(
        MapKey::new("MELODIUM_RUN_ID").map_err(|err| vec![err.to_string()])?,
        Some(request.id.unwrap_or_default().to_string().into()),
    );
    environment.insert(
        MapKey::new("MELODIUM_GROUP_ID").map_err(|err| vec![err.to_string()])?,
        Some(melodium_engine::execution_group_id().to_string().into()),
    );

    if enable_reports {
        use crate::{API_TOKEN, API_URL};

        environment.insert(
            MapKey::new("MELODIUM_API_URL").map_err(|err| vec![err.to_string()])?,
            Some(API_URL.as_str().into()),
        );
        environment.insert(
            MapKey::new("MELODIUM_API_TOKEN").map_err(|err| vec![err.to_string()])?,
            API_TOKEN.as_ref().map(|t| t.as_str().into()),
        );
    }

    // Keys are given through the environment, as arguments are visible to every process.
    if let ModeRequest::DistributionSecretKey { key } = &request.mode {
        environment.insert(
            MapKey::new("MELODIUM_DIST_RECV_KEY").map_err(|err| vec![err.to_string()])?,
            Some(access_key.to_string().into()),
        );
        environment.insert(
            MapKey::new("MELODIUM_DIST_SEND_KEY").map_err(|err| vec![err.to_string()])?,
            Some(key.to_string().into()),
        );
    }

    environment.insert(
        MapKey::new("MELODIUM_RUN_EXECUTOR").map_err(|err| vec![err.to_string()])?,
        Some(executor.to_string().into()),
    );
    environment.insert(
        MapKey::new("MELODIUM_RUN_CONTAINERS").map_err(|err| vec![err.to_string()])?,
        Some(
            request
                .containers
                .iter()
                .map(|container| container.name.clone())
                .collect::<Vec<_>>()
                .join(",")
                .into(),
        ),
    );
    environment.insert(
        MapKey::new("MELODIUM_RUN_SERVICE_CONTAINERS").map_err(|err| vec![err.to_string()])?,
        Some(
            request
                .service_containers
                .iter()
                .map(|container| container.name.clone())
                .collect::<Vec<_>>()
                .join(",")
                .into(),
        ),
    );
    environment.insert(
        MapKey::new("MELODIUM_RUN_VOLUMES").map_err(|err| vec![err.to_string()])?,
        Some(
            request
                .volumes
                .iter()
                .map(|volume| volume.name.clone())
                .collect::<Vec<_>>()
                .join(",")
                .into(),
        ),
    );

    for container in &request.containers {
        environment.insert(
            MapKey::new(format!("MELODIUM_RUN_CONTAINER_{}", container.name))
                .map_err(|err| vec![err.to_string()])?,
            Some(format!("{short_id}-container-custom-{}", container.name).into()),
        );
    }
    for container in &request.service_containers {
        environment.insert(
            MapKey::new(format!("MELODIUM_RUN_SERVICE_CONTAINER_{}", container.name))
                .map_err(|err| vec![err.to_string()])?,
            Some(format!("{short_id}-container-service-{}", container.name).into()),
        );
    }
    for volume in &request.volumes {
        environment.insert(
            MapKey::new(format!("MELODIUM_RUN_VOLUME_{}", volume.name))
                .map_err(|err| vec![err.to_string()])?,
            Some(format!("/media/{}", volume.name).into()),
        );
    }

    let companions: Vec<Companion> = request
        .containers
        .iter()
        .map(|container| Companion {
            description: format!("container `{}`", container.name),
            container: format!("{short_id}-container-custom-{}", container.name),
        })
        .chain(
            request
                .service_containers
                .iter()
                .map(|container| Companion {
                    description: format!("service container `{}`", container.name),
                    container: format!("{short_id}-container-service-{}", container.name),
                }),
        )
        .collect();

    let melodium_service_name = format!("{short_id}-melodium");
    let melodium = Service {
        container_name: Some(Identifier::new(melodium_service_name.as_str()).unwrap()),
        image: Some(
            Image::parse(format!(
                "{}/melodium:{}-{}-{}",
                IMAGES_PULL_SOURCE.get_or_init(|| {
                    std::env::var("MELODIUM_IMAGES_PULL_SOURCE")
                        .unwrap_or("quay.io/melodium".to_string())
                }),
                request.version,
                COMPOSE_IMAGE_BASE,
                executor
            ))
            .map_err(|err| vec![err.to_string()])?,
        ),
        depends_on: compose_spec::ShortOrLong::Short(
            containers
                .iter()
                .filter_map(|container| container.container_name.clone())
                .collect(),
        ),
        environment: compose_spec::ListOrMap::Map(environment),
        command: Some(compose_spec::service::Command::List(match &request.mode {
            ModeRequest::DirectProject {
                entrypoint,
                project: _,
            } => {
                if enable_reports {
                    vec![
                        "run".to_string(),
                        "--api-report".to_string(),
                        "--api-report-disable-status".to_string(),
                        entrypoint.clone(),
                    ]
                } else {
                    vec!["run".to_string(), entrypoint.clone()]
                }
            }
            ModeRequest::DistributionSecretKey { key: _ } => {
                let mut args = vec![
                    "dist".to_string(),
                    "--ip".to_string(),
                    "0.0.0.0".to_string(),
                    "--port".to_string(),
                    "8080".to_string(),
                    "--wait".to_string(),
                    "30".to_string(),
                    "--duration".to_string(),
                    request.max_duration.unwrap_or(0).to_string(),
                ];
                if bind_ip == Ipv4Addr::LOCALHOST {
                    args.push("--localhost".to_string());
                } else {
                    // Containers are reached through a network local to this host.
                    args.push("--disable-tls".to_string());
                    args.push("--allow-plain-tcp".to_string());
                }
                if enable_reports {
                    args.push("--api-report".to_string());
                    args.push("--api-report-disable-status".to_string());
                }
                args
            }
            _ => return Err(vec!["Unsupported mode".to_string()]),
        })),
        //cpus: Some(Cpus::new(request.cpu as f64 / 1000f64).map_err(|err| vec![err.to_string()])?),
        /*mem_limit: Some(compose_spec::service::ByteValue::Megabytes(
            request.memory as u64,
        )),*/
        /*storage_opt: [(
            MapKey::new("size").unwrap(),
            Some(Value::parse(format!("{}M", request.storage))),
        )]
        .into(),*/
        ports: [ShortPort {
            host_ip: Some(Ipv4Addr::UNSPECIFIED.into()),
            ranges: ShortRanges::new(
                None,
                Range::new(8080, None).map_err(|err| vec![err.to_string()])?,
            )
            .map_err(|err| vec![err.to_string()])?,
            protocol: Some(Protocol::Tcp),
        }
        .into()]
        .into(),
        volumes: mounts,
        ..Default::default()
    };

    containers.push(melodium);

    let compose_spec = Compose {
        services: containers
            .into_iter()
            .map(|container| (container.container_name.clone().unwrap(), container))
            .collect(),
        volumes: volumes,
        ..Default::default()
    };

    if let Some(path) = std::env::var_os("MELODIUM_COMPOSE_DUMP") {
        let _ = std::fs::write(
            path,
            serde_yaml::to_string(&compose_spec).unwrap().as_bytes(),
        );
    }

    let mut deployment = Deployment {
        executor,
        project: project_name(
            std::env::var("COMPOSE_PROJECT_NAME").ok().as_deref(),
            &request.id.unwrap_or_default(),
        ),
        specification: Zeroizing::new(
            serde_yaml::to_string(&compose_spec).map_err(|err| vec![err.to_string()])?,
        ),
        containers: std::iter::once(melodium_service_name.clone())
            .chain(
                companions
                    .iter()
                    .map(|companion| companion.container.clone()),
            )
            .collect(),
        up: None,
        removed: false,
    };
    if enable_debug {
        eprintln!("Project: {}", deployment.project);
    }

    let mut child = deployment
        .up(&melodium_service_name)
        .map_err(|err| vec![err.to_string()])?;
    let stdout = Output::follow("Stdout", child.stdout.take(), enable_debug, masker.clone());
    let stderr = Output::follow("Stderr", child.stderr.take(), enable_debug, masker.clone());

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| vec!["Unable to get executor stdin".to_string()])?;
    stdin
        .write_all(deployment.specification.as_bytes())
        .await
        .map_err(|err| vec![err.to_string()])?;
    let _ = stdin.close().await;
    drop(stdin);

    let mut success = false;
    let mut timeout = 0;
    while child
        .try_status()
        .map_err(|err| vec![err.to_string()])?
        .is_none()
    {
        if let Ok(output) = Command::new(executor.to_string())
            .args(&[
                "inspect",
                "--format",
                "{{ .State.Running }}",
                melodium_service_name.as_str(),
            ])
            .output()
            .await
        {
            let status = String::from_utf8_lossy(output.stdout.as_slice())
                .trim()
                .to_string();
            if enable_debug {
                eprintln!(
                    "Status: {:?}",
                    String::from_utf8_lossy(output.stdout.as_slice())
                );
            }
            if status.as_str() == "true" {
                success = true;
                break;
            }
        }
        smol::Timer::after(Duration::from_secs(1)).await;
        timeout += 1;

        // Do not wait more than 10 minutes to launch
        if timeout > 600 {
            break;
        }
    }

    if success {
        let binding = match Command::new(executor.to_string())
            .args(&["port", melodium_service_name.as_str(), "8080/tcp"])
            .output()
            .await
        {
            Ok(output) if output.status.success() => {
                if enable_debug {
                    eprintln!("Port: {}", String::from_utf8_lossy(&output.stdout));
                }
                let port = String::from_utf8_lossy(&output.stdout)
                    .split_once(':')
                    .ok_or_else(|| vec!["Unable to get exposed port".to_string()])?
                    .1
                    .trim()
                    .to_string();
                port.parse::<u16>().map_err(|err| vec![err.to_string()])?
            }
            Ok(output) => return Err(vec![String::from_utf8_lossy(&output.stderr).to_string()]),
            Err(err) => return Err(vec![err.to_string()]),
        };

        if enable_debug {
            let _ = Command::new(executor.to_string())
                .args(["info"])
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .output()
                .await;
            let _ = Command::new(executor.to_string())
                .args(["container", "ls", "-a"])
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .output()
                .await;
            let _ = Command::new(executor.to_string())
                .args(["network", "ls"])
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .output()
                .await;
        }

        let access = Access {
            id: request.id.unwrap_or_default(),
            addresses: vec![bind_ip],
            port: binding,
            key: access_key,
            // Containers are reached through a network local to this host.
            disable_tls: bind_ip != Ipv4Addr::LOCALHOST,
            allow_plain_tcp: bind_ip != Ipv4Addr::LOCALHOST,
        };

        if enable_debug {
            // Without its key, an authentication secret.
            eprintln!(
                "Access: {:?} port {}, TLS {}",
                access.addresses,
                access.port,
                if access.disable_tls {
                    "disabled"
                } else {
                    "enabled"
                }
            );
        }

        Ok((
            access,
            Worker {
                executor,
                container: melodium_service_name,
                companions,
                child,
                masker,
                deployment,
            },
        ))
    } else {
        if matches!(child.try_status(), Ok(Some(_))) {
            deployment.up = None;
        }
        deployment.end_up();
        let _ = child.kill();
        let mut errors = match child.status().await {
            Ok(status) => vec![
                stdout.last_lines().await.join("\n"),
                stderr.last_lines().await.join("\n"),
                format!("Executor '{executor}' exit code: {status}"),
            ],
            Err(err) => vec![err.to_string()],
        };
        errors.extend(deployment.remove().await.err());
        Err(errors)
    }
}

#[cfg(test)]
mod project_tests {
    use super::*;

    const ID: Uuid = Uuid::from_u128(0x21421421_2142_4142_8142_142142142142);

    #[test]
    fn each_worker_has_its_own_project() {
        assert_ne!(
            project_name(None, &Uuid::new_v4()),
            project_name(None, &Uuid::new_v4())
        );
    }

    #[test]
    fn projects_have_names_compose_accepts() {
        for (prefix, expected) in [
            (None, "melodium-21421421-2142-4142-8142-142142142142"),
            (Some(""), "melodium-21421421-2142-4142-8142-142142142142"),
            (Some("--"), "melodium-21421421-2142-4142-8142-142142142142"),
            (Some("ci"), "ci-21421421-2142-4142-8142-142142142142"),
            (
                Some("_My Project.1"),
                "my-project-1-21421421-2142-4142-8142-142142142142",
            ),
            (Some("été"), "t--21421421-2142-4142-8142-142142142142"),
        ] {
            assert_eq!(project_name(prefix, &ID), expected);
        }
    }
}

#[cfg(test)]
mod stopping_tests {
    use super::*;

    fn at(milliseconds: i64) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::from_timestamp_millis(milliseconds).unwrap()
    }

    #[test]
    fn names_the_container_that_ended_first() {
        // The executor is stopped by Compose, quicker than the worker.
        let finished = vec![("ci", at(1_300), 143), ("database", at(0), 3)];
        assert_eq!(stopping(Some(at(1_400)), finished), [("database", 3)]);
    }

    #[test]
    fn names_a_container_killed_or_ending_without_failure() {
        for code in [0, 137, 143] {
            let finished = vec![("ci", at(1_300), 143), ("database", at(0), code)];
            assert_eq!(stopping(Some(at(1_400)), finished), [("database", code)]);
        }
    }

    #[test]
    fn names_containers_failing_together_but_not_those_stopped() {
        let finished = vec![
            ("cache", at(200), 1),
            ("ci", at(300), 143),
            ("database", at(0), 3),
            // Fails because it is stopped.
            ("queue", at(1_200), 2),
        ];
        assert_eq!(
            stopping(Some(at(1_400)), finished),
            [("database", 3), ("cache", 1)]
        );
    }

    #[test]
    fn names_nothing_when_the_worker_ended_first() {
        let finished = vec![("ci", at(1_300), 143), ("database", at(1_200), 1)];
        assert_eq!(stopping(Some(at(0)), finished), []);
        assert_eq!(stopping::<&str, _>(Some(at(0)), vec![]), []);
    }
}

#[cfg(test)]
mod needs_tests {
    use super::*;

    fn request(system: Option<System>) -> Request {
        let mut request: Request = serde_json::from_value(serde_json::json!({
            "version": "0.11.2", "mode": "direct", "volumes": [], "containers": [],
            "service_containers": [], "tags": []
        }))
        .unwrap();
        request.system = crate::api::SystemRequest(system);
        request
    }

    fn os(family: OsFamily, distribution: Option<&str>, version: Option<&str>) -> Option<System> {
        Some(System::Os(crate::api::Os {
            family,
            distribution: distribution.map(str::to_string),
            version: version.map(str::to_string),
        }))
    }

    #[test]
    fn satisfied() {
        assert!(check_needs(&request(None), Arch::Amd64).is_ok());
        assert!(check_needs(&request(os(OsFamily::Linux, None, None)), Arch::Amd64).is_ok());
        assert!(check_needs(
            &request(os(OsFamily::Linux, Some("alpine"), None)),
            Arch::Amd64
        )
        .is_ok());
    }

    #[test]
    fn secrets_stored_on_api_melodium_tech() {
        let mut request = request(None);
        request.containers.push(container("builder", None));
        request.containers[0].pull_secret_name = Some("registry".to_string());
        let mut service: crate::api::ServiceContainer = serde_json::from_value(serde_json::json!({
            "name": "postgres", "image": "postgres:16", "pull_secret": "{}", "memory": 100,
            "cpu": 100, "storage": 100, "mounts": [], "env": {"POSTGRES_USER": "ci"},
            "command": null
        }))
        .unwrap();
        // Given by value, as other variables.
        service
            .env
            .insert("POSTGRES_DB".to_string(), "ci".to_string());
        request.service_containers.push(service.clone());
        assert_eq!(check_needs(&request, Arch::Amd64).unwrap_err().len(), 1);

        service
            .secret_env
            .insert("POSTGRES_PASSWORD".to_string(), "ci/postgres".to_string());
        request.service_containers[0] = service;
        assert_eq!(
            check_needs(&request, Arch::Amd64).unwrap_err(),
            vec![
                "Compose location cannot give secrets stored on api.melodium.tech, such as the pull secret of container 'builder'".to_string(),
                "Compose location cannot give secrets stored on api.melodium.tech, such as variable 'POSTGRES_PASSWORD' of service container 'postgres'".to_string(),
            ]
        );
    }

    #[test]
    fn edition() {
        let mut request = request(None);
        assert!(check_needs(&request, Arch::Amd64).is_ok());
        for edition in ["standard", "container"] {
            request.edition = Some(edition.to_string());
            assert!(check_needs(&request, Arch::Amd64).is_ok());
        }
        request.edition = Some("desktop".to_string());
        let errors = check_needs(&request, Arch::Amd64).unwrap_err();
        assert!(errors[0].contains("desktop"));
    }

    #[test]
    fn refused() {
        for system in [
            os(OsFamily::Linux, Some("alpine"), Some("3.20")),
            os(OsFamily::Linux, Some("ubuntu"), None),
            os(OsFamily::Linux, Some("ubuntu"), Some("24.04")),
            os(OsFamily::Windows, None, None),
            os(OsFamily::Macos, None, None),
            os(OsFamily::Unknown, None, None),
            Some(System::Image("nixos-ci".to_string())),
        ] {
            let errors = check_needs(&request(system), Arch::Amd64).unwrap_err();
            assert_eq!(errors.len(), 1);
        }
    }

    fn container(name: &str, arch: Option<Arch>) -> crate::api::Container {
        crate::api::Container {
            name: name.to_string(),
            image: "alpine".to_string(),
            pull_secret: "{}".to_string(),
            pull_secret_name: None,
            memory: 100,
            cpu: 100,
            storage: 100,
            arch,
            mounts: vec![],
            gpu: None,
        }
    }

    #[test]
    fn gpu() {
        let gpu = crate::api::Gpu {
            count: 1,
            vendor: None,
            model: Some("L4".to_string()),
            memory: None,
        };
        let mut request = request(None);
        request.containers = vec![container("torch", None)];
        assert!(check_needs(&request, Arch::Amd64).is_ok());

        request.gpu = Some(gpu.clone());
        request.containers[0].gpu = Some(gpu);
        assert_eq!(
            check_needs(&request, Arch::Amd64).unwrap_err(),
            vec![
                "Compose location cannot satisfy GPU needs yet, such as the 1 L4 GPU requested for the worker".to_string(),
                "Compose location cannot satisfy GPU needs yet, such as the 1 L4 GPU requested for container 'torch'".to_string(),
            ]
        );
    }

    #[test]
    fn architecture() {
        let mut request = request(None);
        assert!(check_needs(&request, Arch::Arm64).is_ok());

        request.arch = Some(Arch::Arm64);
        request.containers = vec![container("main", Some(Arch::Arm64))];
        assert!(check_needs(&request, Arch::Arm64).is_ok());

        let errors = check_needs(&request, Arch::Amd64).unwrap_err();
        assert_eq!(errors.len(), 2);
        assert!(errors[0].contains("the worker"));
        assert!(errors[1].contains("container 'main'"));

        request.arch = None;
        request.containers = vec![
            container("a", Some(Arch::Amd64)),
            container("b", Some(Arch::Wasm32)),
            container("c", None),
        ];
        let errors = check_needs(&request, Arch::Amd64).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("'wasm32'"));
    }

    #[test]
    fn host_is_known() {
        assert_ne!(Arch::host(), Arch::Unknown);
    }
}

#[cfg(test)]
mod hostname_tests {
    use super::*;

    #[test]
    fn valid_names_are_kept() {
        assert_eq!(hostname("postgres"), "postgres");
        assert_eq!(hostname("build-x86-64.local"), "build-x86-64.local");
    }

    #[test]
    fn invalid_characters_are_replaced() {
        assert_eq!(
            hostname("build_x86_64-unknown-linux-gnu"),
            "build-x86-64-unknown-linux-gnu"
        );
        assert_eq!(hostname("_step_"), "step");
        assert!(Hostname::new(hostname("test x86_64")).is_ok());
    }
}

#[cfg(test)]
mod socket_tests {
    use super::*;

    #[test]
    fn local_path_is_kept() {
        assert_eq!(
            socket_path(&Executor::Podman, "/run/user/1000/podman/podman.sock\n"),
            Ok("/run/user/1000/podman/podman.sock".to_string())
        );
    }

    #[test]
    fn unix_address_gives_its_path() {
        let path = socket_path(&Executor::Podman, "unix:///tmp/podman.sock\n").unwrap();
        assert_eq!(path, "/tmp/podman.sock");
        assert!(HostPath::new(path.as_str()).is_ok());
    }

    #[test]
    fn other_addresses_are_refused() {
        for reported in [
            "tcp://127.0.0.1:8888",
            "ssh://core@localhost:2222/run/user/1000/podman/podman.sock",
        ] {
            let errors = socket_path(&Executor::Podman, reported).unwrap_err();
            assert!(errors[0].contains(reported), "{errors:?}");
        }
    }

    #[test]
    fn nothing_reported_is_refused() {
        assert!(socket_path(&Executor::Podman, " \n").is_err());
    }
}

#[cfg(test)]
mod executor_tests {
    use super::*;

    const IDLE: [&str; 3] = ["/bin/sh", "-c", "trap : TERM INT; sleep 9999999999d & wait"];

    fn container() -> crate::api::Container {
        crate::api::Container {
            name: "scanner".to_string(),
            image: "docker.io/aquasec/trivy:0.77.0".to_string(),
            pull_secret: "{}".to_string(),
            pull_secret_name: None,
            memory: 100,
            cpu: 100,
            storage: 100,
            arch: None,
            mounts: vec![crate::api::VolumeMount {
                name: "data".to_string(),
                mount_point: "/mnt/data".to_string(),
            }],
            gpu: None,
        }
    }

    #[test]
    fn idles_through_its_entrypoint() {
        let service = executor_service("0123abcd", &container()).unwrap();

        assert_eq!(
            service.entrypoint,
            Some(compose_spec::service::Command::List(
                IDLE.iter().map(|arg| arg.to_string()).collect()
            ))
        );
        // Setting the entrypoint drops the command of the image, so nothing is appended to it.
        assert_eq!(service.command, None);
        assert_eq!(
            service.container_name.unwrap().as_str(),
            "0123abcd-container-custom-scanner"
        );
        assert_eq!(service.volumes.len(), 1);
    }

    #[test]
    fn entrypoint_is_given_to_compose() {
        let service = executor_service("0123abcd", &container()).unwrap();
        let yaml = serde_yaml::to_value(&service).unwrap();

        assert_eq!(
            yaml["entrypoint"],
            serde_yaml::to_value(IDLE).unwrap(),
            "{}",
            serde_yaml::to_string(&service).unwrap()
        );
        assert!(yaml.get("command").is_none());
    }
}
