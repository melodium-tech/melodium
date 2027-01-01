pub mod arch;
pub mod source;
pub mod system;

use crate::api;
use arch::*;
use fs_mel::filesystem::*;
use melodium_core::common::{descriptor::DataType, executive::Secret as ExecutiveSecret};
use melodium_core::*;
use melodium_macro::{mel_data, mel_function, mel_treatment};
use process_mel::exec::*;
use std::collections::BTreeMap;
use std_mel::data::map::*;
use std_mel::data::string_map::*;

/// Retrieve an executor by name from the current work environment.
///
/// `name` identifies the executor (container or Kubernetes pod) to look up.
/// When `name` is `None`, a local executor is returned directly.
///
/// `executor` is emitted when the executor is found and ready.
/// `failed` and `error` are emitted if the executor cannot be located or initialised.
///
/// ```mermaid
/// graph LR
///     T("getExecutor()")
///     N["〈🟦〉"] -->|name| T
///     T -->|executor| E["〈🟩〉"]
///     T -->|error| ER["〈🟫〉"]
///     T -->|failed| F["〈🟥〉"]
///     style N fill:#ffffff,stroke:#ffffff
///     style E fill:#ffffff,stroke:#ffffff
///     style ER fill:#ffffff,stroke:#ffffff
///     style F fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    input name Block<Option<string>>
    output executor Block<Executor>
    output error Block<string>
    output failed Block<void>
)]
pub async fn getExecutor() {
    #[cfg(feature = "real")]
    if let Ok(name) = name.recv_one_as::<Option<String>>().await {
        if let Some(name) = name {
            match std::env::var("MELODIUM_RUN_EXECUTOR").as_deref() {
                Ok("podman") | Ok("docker") => {
                    match crate::container::ContainerExecutor::try_new(name).await {
                        Ok(container_exec) => {
                            let _ = executor
                                .send_one_as(std::sync::Arc::new(Executor {
                                    executor: std::sync::Arc::new(container_exec),
                                })
                                    as std::sync::Arc<dyn Data>)
                                .await;
                        }
                        Err(err) => {
                            let _ = failed.send_one_as(()).await;
                            let _ = error.send_one_as(err).await;
                        }
                    }
                }
                _ => {
                    #[cfg(feature = "kubernetes")]
                    {
                        match crate::kube::KubeExecutor::try_new(name).await {
                            Ok(kube_exec) => {
                                let _ = executor
                                    .send_one_as(std::sync::Arc::new(Executor {
                                        executor: std::sync::Arc::new(kube_exec),
                                    })
                                        as std::sync::Arc<dyn Data>)
                                    .await;
                            }
                            Err(err) => {
                                let _ = failed.send_one_as(()).await;
                                let _ = error.send_one_as(err).await;
                            }
                        }
                    }
                    #[cfg(not(feature = "kubernetes"))]
                    {
                        let _ = failed.send_one_as(()).await;
                        let _ = error.send_one_as("Executor name not set".to_string()).await;
                    }
                }
            }
        } else {
            let _ = executor
                .send_one_as(std::sync::Arc::new(Executor {
                    executor: std::sync::Arc::new(process_mel::local::LocalExecutorEngine {}),
                }) as std::sync::Arc<dyn Data>)
                .await;
        }
    }
    #[cfg(feature = "mock")]
    {
        let _ = failed.send_one_as(()).await;
        let _ = error.send_one_as("Mock mode".to_string()).await;
    }
}

/// Retrieve a filesystem handle by volume name from the current work environment.
///
/// `name` identifies the volume to look up (container volume or Kubernetes persistent volume).
/// Paths given to the filesystem are relative to the volume and stay within it: `..`, absolute
/// paths and links leading out of it are refused, including links that executors sharing the
/// volume create meanwhile.
///
/// `filesystem` is emitted when the volume is found and ready.
/// `failed` and `error` are emitted if the volume cannot be located.
///
/// ```mermaid
/// graph LR
///     T("getFileSystem()")
///     N["〈🟦〉"] -->|name| T
///     T -->|filesystem| FS["〈🟩〉"]
///     T -->|error| ER["〈🟫〉"]
///     T -->|failed| F["〈🟥〉"]
///     style N fill:#ffffff,stroke:#ffffff
///     style FS fill:#ffffff,stroke:#ffffff
///     style ER fill:#ffffff,stroke:#ffffff
///     style F fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    input name Block<string>
    output filesystem Block<FileSystem>
    output error Block<string>
    output failed Block<void>
)]
pub async fn getFileSystem() {
    #[cfg(feature = "real")]
    if let Ok(name) = name.recv_one_as::<String>().await {
        match crate::volume::volume_root(&name) {
            Ok(root) => {
                let _ = filesystem
                    .send_one_as(std::sync::Arc::new(FileSystem {
                        filesystem: std::sync::Arc::new(
                            fs_mel::rooted::RootedFileSystemEngine::new(root),
                        ),
                    }) as std::sync::Arc<dyn Data>)
                    .await;
            }
            Err(err) => {
                let _ = failed.send_one_as(()).await;
                let _ = error.send_one_as(err).await;
            }
        }
    }
    #[cfg(feature = "mock")]
    {
        let _ = failed.send_one_as(()).await;
        let _ = error.send_one_as("Mock mode".to_string()).await;
    }
}

/// Container specification for a work request.
///
/// Used in `distant` to request containers that run alongside the Mélodium engine as executors.
/// The pull secret is held apart, and only given with the request, as `distant` tells.
#[mel_data]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Container(
    pub api::Container,
    #[serde(default)] pub Option<ExecutiveSecret>,
);

/// Build a `Container` specification.
///
/// - `name`: unique name for this container within the request.
/// - `memory`: memory allocated in megabytes.
/// - `cpu`: CPU allocated in millicores.
/// - `storage`: ephemeral storage in megabytes.
/// - `arch`: CPU architecture required, none meaning the one of the machine the worker runs on.
/// - `mounts`: list of volume mounts.
/// - `image`: container image reference.
/// - `pull_secret`: optional image pull secret, the registry credentials as a Docker configuration JSON (defaults to `"{}"`), given with the request as `distant` tells.
#[mel_function]
pub fn container(
    name: string,
    memory: u32,
    cpu: u32,
    storage: u32,
    arch: Option<Arch>,
    mounts: Vec<Mount>,
    image: string,
    pull_secret: Option<Secret<string>>,
) -> Container {
    Container(
        api::Container {
            name,
            image,
            pull_secret: "{}".to_string(),
            pull_secret_name: None,
            memory,
            cpu,
            storage,
            arch: arch.map(|arch| arch.0),
            mounts: mounts.into_iter().map(|mount| mount.0).collect(),
            gpu: None,
        },
        pull_secret,
    )
}

/// Return `container` with dedicated GPUs, replacing those it already had.
///
/// The GPUs of a container add up to those of the engine and of the other containers of the request,
/// and all must fit one machine, as `distant` tells.
#[mel_function]
pub fn container_with_gpu(container: Container, gpu: Gpu) -> Container {
    let mut container = container;
    container.0.gpu = Some(gpu.0);
    container
}

/// Service container specification for a work request.
///
/// Service containers run alongside the Mélodium engine and are accessible as network services,
/// but are not directly used as executors.
/// The pull secret and the secret variables are held apart, and only given with the request,
/// as `distant` tells.
#[mel_data]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServiceContainer(
    pub api::ServiceContainer,
    #[serde(default)] pub Option<ExecutiveSecret>,
    /// Secret variables, none for those given without a `Secret<string>`.
    #[serde(default)]
    pub BTreeMap<String, Option<ExecutiveSecret>>,
);

/// Build a `ServiceContainer` specification.
///
/// - `name`: unique name for this service container.
/// - `memory`, `cpu`, `storage`, `arch`, `mounts`, `image`, `pull_secret`: same as `|container`.
/// - `env`: optional environment variables for the container.
/// - `secret_env`: optional variables given as `Secret<string>`, or `Option<Secret<string>>` as
/// `std/secret::|locate` gives, replacing those of `env` with the same name, given with the
/// request as `distant` tells.
/// - `command`: optional entrypoint override.
#[mel_function]
pub fn service_container(
    name: string,
    memory: u32,
    cpu: u32,
    storage: u32,
    arch: Option<Arch>,
    mounts: Vec<Mount>,
    image: string,
    pull_secret: Option<Secret<string>>,
    env: Option<StringMap>,
    secret_env: Option<Map>,
    command: Option<Vec<string>>,
) -> ServiceContainer {
    let secret_env = secret_env
        .map(|map| map.map)
        .unwrap_or_default()
        .into_iter()
        .map(|(name, value)| {
            let secret = match value {
                Value::Option(Some(value)) => match *value {
                    Value::Secret(secret) if secret.datatype() == &DataType::String => Some(secret),
                    _ => None,
                },
                Value::Secret(secret) if secret.datatype() == &DataType::String => Some(secret),
                _ => None,
            };
            (name, secret)
        })
        .collect();
    ServiceContainer(
        api::ServiceContainer {
            name,
            image,
            pull_secret: "{}".to_string(),
            pull_secret_name: None,
            memory,
            cpu,
            storage,
            arch: arch.map(|arch| arch.0),
            mounts: mounts.into_iter().map(|mount| mount.0).collect(),
            gpu: None,
            env: env.map(|map| map.map).unwrap_or_default(),
            secret_env: Default::default(),
            command: command,
        },
        pull_secret,
        secret_env,
    )
}

/// Return `container` with dedicated GPUs, replacing those it already had.
///
/// The GPUs of a service container add up to those of the engine and of the other containers of the request,
/// and all must fit one machine, as `distant` tells.
#[mel_function]
pub fn service_container_with_gpu(container: ServiceContainer, gpu: Gpu) -> ServiceContainer {
    let mut container = container;
    container.0.gpu = Some(gpu.0);
    container
}

/// GPUs needed by the engine of a worker, or by one of its containers.
///
/// Given to `distant` for the engine, and to containers with `|container_with_gpu` and `|service_container_with_gpu`.
/// GPUs are dedicated to whoever declares them, and all the GPU needs of one request must fit one machine,
/// so they cannot name different vendors or models.
///
/// `ToString` and `Display` return the count followed by the vendor, the model and the minimum memory when given
/// (e.g. `"1 GPU"`, `"2 L4 GPUs"`, `"1 nvidia L4 GPU of at least 20000 MB"`).
#[mel_data(
    traits (PartialEquality Serialize Deserialize Display ToString)
)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gpu(pub api::Gpu);

impl melodium_core::executive::ToString for Gpu {
    fn to_string(&self) -> String {
        format!("{}", self.0)
    }
}

impl melodium_core::executive::Display for Gpu {
    fn display(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
        write!(f, "{}", self.0)
    }
}

/// Return `count` GPUs of any vendor and model.
///
/// `count` is at least 1.
#[mel_function]
pub fn gpu(count: u32) -> Gpu {
    Gpu(api::Gpu {
        count,
        vendor: None,
        model: None,
        memory: None,
    })
}

/// Return `count` GPUs of the given model (e.g. `"L4"`, `"H100"`), compared case-insensitively.
///
/// `count` is at least 1.
#[mel_function]
pub fn gpu_model(count: u32, model: string) -> Gpu {
    Gpu(api::Gpu {
        count,
        vendor: None,
        model: Some(model),
        memory: None,
    })
}

/// Return `count` GPUs, of the given vendor (e.g. `"nvidia"`) and model (e.g. `"L4"`) when given, compared case-insensitively,
/// each having at least `memory` megabytes of memory when given.
///
/// `count` is at least 1, and `memory` more than 0.
#[mel_function]
pub fn gpu_spec(
    count: u32,
    vendor: Option<string>,
    model: Option<string>,
    memory: Option<u32>,
) -> Gpu {
    Gpu(api::Gpu {
        count,
        vendor,
        model,
        memory,
    })
}

/// A volume mount point that maps a named volume into a container.
#[mel_data]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mount(pub api::VolumeMount);

/// Build a `Mount` that maps `name` to `point` inside a container.
#[mel_function]
pub fn mount(name: string, point: string) -> Mount {
    Mount(api::VolumeMount {
        name,
        mount_point: point,
    })
}

/// A shared filesystem volume for work requests.
#[mel_data]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Volume(pub api::Volume);

/// Build a `Volume` with the given `name` and `storage` size in megabytes.
///
/// A volume belongs to the worker it is requested for, where the engine and the containers mounting it share it.
/// It is empty when the worker starts and is removed once the worker has ended, wherever the worker is spawned:
/// workers declaring a volume of the same name each have theirs. To give files to another worker or to a later run,
/// use the artifacts and the caches of `cicd`.
#[mel_function]
pub fn volume(name: string, storage: u32) -> Volume {
    Volume(api::Volume { name, storage })
}
