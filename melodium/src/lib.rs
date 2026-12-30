//! Mélodium main library and binary
//!
//! Please refer to the [Mélodium Project](https://melodium.tech/),
//! [Mélodium Book](https://doc.melodium.tech/book/en/),
//! or [Mélodium Documentation](https://doc.melodium.tech/latest/en/) for usage.
//!
//! Please refer to the [crates.io page](https://crates.io/crates/melodium) or
//! [project repository](https://gitlab.com/melodium/melodium) for compilation or development information.

#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc = include_str!("../README.md")]

use async_channel::{unbounded, Receiver};
use colored::Colorize;
use futures::io::{AsyncWriteExt, BufWriter};
use futures::StreamExt;
use melodium_common::{
    descriptor::{
        Collection, Entry, Identifier, LoadingError, LoadingResult, Package, PackageRequirement,
        VersionReq,
    },
    executive::{Level, Log, Secret, SecretSource, Value},
};
use melodium_engine::interruption::live_until_interrupted;
pub use melodium_engine::interruption::Interruption;
use melodium_engine::{
    debug::{DebugLevel, Event},
    LogicResult,
};
pub use melodium_loader::LoadingConfig;
use melodium_loader::{Compo, Loader, PackageInfo};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

#[cfg(feature = "fs")]
pub mod new;

pub const VERSION: &'static str = env!("CARGO_PKG_VERSION");
pub const TARGET: &'static str = env!("TARGET");
pub const TARGET_FEATURES: &'static str = env!("TARGET_FEATURE");
pub const BUILD_HOST: &'static str = env!("HOST");

pub type LaunchedSignalFuture = Box<
    dyn FnOnce(
        Result<(), String>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'static>>,
>;
pub type EndedSignalFuture =
    Box<dyn FnOnce() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'static>>>;

pub fn load_all(
    mut config: LoadingConfig,
) -> LoadingResult<(Vec<Arc<dyn PackageInfo>>, Arc<Collection>)> {
    config.extend(core_config());

    let loader = Loader::new(config);
    loader.load_all().and_then(|_| {
        loader
            .build()
            .and_then(|coll| LoadingResult::new_success((loader.packages(), coll)))
    })
}

pub fn load_compo(
    content: &str,
    entrypoint: &str,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    config.extend(core_config());

    Compo::parse(content).and_then(|compo| {
        let loader = Loader::new(config);
        loader
            .load_package(&PackageRequirement {
                package: compo.name,
                version_requirement: VersionReq::parse(&format!("={}", compo.version)).unwrap(),
            })
            .and_then(|pkg| {
                if let Some(main) = pkg.entrypoints().get(entrypoint) {
                    loader
                        .load(&main.into())
                        .and(LoadingResult::new_success(pkg))
                } else {
                    LoadingResult::new_failure(LoadingError::no_entry_point_provided(245))
                }
            })
            .and_then(|pkg| {
                loader
                    .build()
                    .and_then(|collection| LoadingResult::new_success((pkg, collection)))
            })
    })
}

pub fn load_compo_all_entrypoints(
    content: &str,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    config.extend(core_config());

    Compo::parse(content).and_then(|compo| {
        let loader = Loader::new(config);
        loader
            .load_package(&PackageRequirement {
                package: compo.name,
                version_requirement: VersionReq::parse(&format!("={}", compo.version)).unwrap(),
            })
            .and_then(|pkg| {
                let mut result = LoadingResult::new_success(Arc::clone(&pkg));
                for (_, id) in pkg.entrypoints() {
                    result = result.and(
                        loader
                            .load(&id.into())
                            .and(LoadingResult::new_success(Arc::clone(&pkg))),
                    )
                }
                result
            })
            .and_then(|pkg| {
                loader
                    .build()
                    .and_then(|collection| LoadingResult::new_success((pkg, collection)))
            })
    })
}

pub fn load_compo_force_entrypoint(
    content: &str,
    identifier: &Identifier,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    config.extend(core_config());

    Compo::parse(content).and_then(|compo| {
        let loader = Loader::new(config);
        loader
            .load_package(&PackageRequirement {
                package: compo.name,
                version_requirement: VersionReq::parse(&format!("={}", compo.version)).unwrap(),
            })
            .and_then(|pkg| {
                loader
                    .load(&identifier.into())
                    .and(LoadingResult::new_success(pkg))
            })
            .and_then(|pkg| {
                loader
                    .build()
                    .and_then(|collection| LoadingResult::new_success((pkg, collection)))
            })
    })
}

pub fn load_raw(
    raw: Arc<Vec<u8>>,
    entrypoint: &str,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    config.extend(core_config());

    let loader = Loader::new(config);
    loader
        .load_raw(raw)
        .and_then(|pkg| {
            if let Some(main) = pkg.entrypoints().get(entrypoint) {
                loader
                    .load(&main.into())
                    .and(LoadingResult::new_success(pkg))
            } else {
                LoadingResult::new_failure(LoadingError::no_entry_point_provided(238))
            }
        })
        .and_then(|pkg| {
            loader
                .build()
                .and_then(|collection| LoadingResult::new_success((pkg, collection)))
        })
}

pub fn load_raw_all_entrypoints(
    raw: Arc<Vec<u8>>,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    config.extend(core_config());

    let loader = Loader::new(config);
    loader
        .load_raw(raw)
        .and_then(|pkg| {
            let mut result = LoadingResult::new_success(Arc::clone(&pkg));
            for (_, id) in pkg.entrypoints() {
                result = result.and(
                    loader
                        .load(&id.into())
                        .and(LoadingResult::new_success(Arc::clone(&pkg))),
                )
            }
            result
        })
        .and_then(|pkg| {
            loader
                .build()
                .and_then(|collection| LoadingResult::new_success((pkg, collection)))
        })
}

pub fn load_raw_force_entrypoint(
    raw: Arc<Vec<u8>>,
    identifier: &Identifier,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    config.extend(core_config());

    let loader = Loader::new(config);
    loader
        .load_raw(raw)
        .and_then(|pkg| {
            loader
                .load(&identifier.into())
                .and(LoadingResult::new_success(pkg))
        })
        .and_then(|pkg| {
            loader
                .build()
                .and_then(|collection| LoadingResult::new_success((pkg, collection)))
        })
}

pub fn load_file(
    file: PathBuf,
    entrypoint: &str,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    if file
        .file_name()
        .map(|file_name| file_name == "Compo.toml")
        .unwrap_or(false)
    {
        config.search_locations.push(file.clone());
        match std::fs::read_to_string(&file) {
            Ok(content) => load_compo(&content, entrypoint, config),
            Err(err) => LoadingResult::new_failure(LoadingError::unreachable_file(
                246,
                file,
                err.to_string(),
            )),
        }
    } else {
        match std::fs::read(&file) {
            Ok(content) => load_raw(Arc::new(content), entrypoint, config),
            Err(err) => LoadingResult::new_failure(LoadingError::unreachable_file(
                193,
                file,
                err.to_string(),
            )),
        }
    }
}

pub fn load_file_all_entrypoints(
    file: PathBuf,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    if file
        .file_name()
        .map(|file_name| file_name == "Compo.toml")
        .unwrap_or(false)
    {
        config.search_locations.push(file.clone());
        match std::fs::read_to_string(&file) {
            Ok(content) => load_compo_all_entrypoints(&content, config),
            Err(err) => LoadingResult::new_failure(LoadingError::unreachable_file(
                247,
                file,
                err.to_string(),
            )),
        }
    } else {
        match std::fs::read(&file) {
            Ok(content) => load_raw_all_entrypoints(Arc::new(content), config),
            Err(err) => LoadingResult::new_failure(LoadingError::unreachable_file(
                244,
                file,
                err.to_string(),
            )),
        }
    }
}

pub fn load_file_force_entrypoint(
    file: PathBuf,
    identifier: &Identifier,
    mut config: LoadingConfig,
) -> LoadingResult<(Arc<dyn PackageInfo>, Arc<Collection>)> {
    if file
        .file_name()
        .map(|file_name| file_name == "Compo.toml")
        .unwrap_or(false)
    {
        config.search_locations.push(file.clone());
        match std::fs::read_to_string(&file) {
            Ok(content) => load_compo_force_entrypoint(&content, identifier, config),
            Err(err) => LoadingResult::new_failure(LoadingError::unreachable_file(
                248,
                file,
                err.to_string(),
            )),
        }
    } else {
        match std::fs::read(&file) {
            Ok(content) => load_raw_force_entrypoint(Arc::new(content), identifier, config),
            Err(err) => LoadingResult::new_failure(LoadingError::unreachable_file(
                243,
                file,
                err.to_string(),
            )),
        }
    }
}

/// Secret sources given to the engines of this build, besides `env` and `file`.
///
/// With distribution, `api` reads the secrets stored on api.melodium.tech, `api-id` gives the
/// identity tokens of the run, and `api-run` the token of the run, on its workers. Elsewhere
/// they refuse their secrets, telling why, and the schemes stay reserved: no model can register
/// them.
pub fn secret_sources() -> Vec<(String, Arc<dyn SecretSource>)> {
    #[allow(unused_mut)]
    let mut sources: Vec<(String, Arc<dyn SecretSource>)> = Vec::new();
    #[cfg(feature = "distribution")]
    {
        let source = work_mel::secret::ApiSource::from_environment();
        sources.push((
            work_mel::secret::IDENTITY_SCHEME.to_string(),
            work_mel::secret::ApiIdentitySource::new(&source),
        ));
        sources.push((
            work_mel::secret::RUN_SCHEME.to_string(),
            work_mel::secret::ApiRunSource::new(&source),
        ));
        sources.push((work_mel::secret::SCHEME.to_string(), source));
    }
    sources
}

pub async fn launch(
    collection: Arc<Collection>,
    identifier: &Identifier,
    parameters: HashMap<String, Value>,
    log_path: Option<PathBuf>,
    debug_path: Option<PathBuf>,
    debug_level: Option<DebugLevel>,
    enable_reports: bool,
    enable_status: bool,
    tags: Option<Vec<String>>,
    check_secrets: bool,
) -> LogicResult<Option<Interruption>> {
    // `DebugLevel::Detailed` makes every `Output::send_many`/`send_one` clone the full
    // transmitted payload into a `DataContent::Values` debug event (see
    // melodium-engine/src/transmission/output.rs) instead of just a `Count`. For a
    // `Stream<byte>` moving meaningful data (a compiled binary, a tarball, ...), that
    // duplicates the entire data volume into `World`'s internal debug channel, which is
    // unbounded and has no byte-size-aware cap downstream either - confirmed locally to
    // grow to 8+ GB RSS and OOM-kill from copying a single 300 MB file with a debug
    // listener attached (e.g. via --api-report), even though the copy itself is under
    // 100 MB/s of extra RSS with no listener attached at all. `Basic` still gives full
    // track lifecycle and per-transmission `Count` visibility at negligible cost, so unless
    // the caller explicitly picked a level, it's used whenever something will actually
    // consume debug events, and `None` otherwise, to not pay even that when nothing is
    // listening.
    let debug_level = debug_level.unwrap_or_else(|| {
        if debug_path.is_some() || enable_reports || enable_status {
            DebugLevel::Basic
        } else {
            DebugLevel::None
        }
    });
    let engine = melodium_engine::new_engine(collection, Level::Trace, debug_level);
    for (scheme, source) in secret_sources() {
        // Given before genesis, so never refused.
        let _ = engine.add_secret_source(&scheme, source);
    }

    let mut monitoring: futures::stream::FuturesUnordered<Monitoring> =
        futures::stream::FuturesUnordered::new();

    let (logs_stdout_sender, logs_stdout_receiver) = unbounded();
    engine.add_logs_listener(logs_stdout_sender);
    // TODO for WASM
    #[cfg(not(target_os = "unknown"))]
    monitoring.push(smol::spawn(async move {
        display_logs(logs_stdout_receiver).await
    }));
    if let Some(log_path) = log_path.clone() {
        let (logs_write_sender, logs_write_receiver) = unbounded();
        engine.add_logs_listener(logs_write_sender);
        // TODO for WASM
        #[cfg(not(target_os = "unknown"))]
        monitoring.push(smol::spawn(async move {
            write_logs(log_path, logs_write_receiver).await
        }));
    }
    if let Some(debug_path) = debug_path {
        let (debug_write_sender, debug_write_receiver) = unbounded();
        engine.add_debug_listener(debug_write_sender);
        // TODO for WASM
        #[cfg(not(target_os = "unknown"))]
        monitoring.push(smol::spawn(async move {
            write_debug(debug_path, debug_write_receiver).await
        }));
    }

    let mut signal_launched: Option<LaunchedSignalFuture> = None;
    let mut signal_ended: Option<EndedSignalFuture> = None;

    // TODO for WASM
    #[cfg(not(target_os = "unknown"))]
    #[cfg(feature = "work-mel")]
    if enable_reports || enable_status {
        let (
            program_dump_sender,
            logs_report_sender,
            debug_report_sender,
            full_join,
            status_reporting,
        ) = crate::api_report(
            enable_reports,
            enable_status,
            work_mel::api::ModeRequest::Direct,
            tags,
        )
        .await;
        signal_launched = status_reporting.launched;
        signal_ended = status_reporting.ended;
        monitoring.push(full_join);
        engine.add_logs_listener(logs_report_sender);
        engine.add_debug_listener(debug_report_sender);
        let program_dump = melodium_share::ProgramDump {
            collection: melodium_share::Collection::from_entrypoint(
                &engine.collection(),
                identifier,
            ),
            entrypoint: melodium_share::Identifier::from(identifier),
            parameters: parameters
                .iter()
                .map(|(k, v)| (k.clone(), melodium_share::RawValue::from(v)))
                .collect(),
        };
        let _ = program_dump_sender.send(program_dump).await;
    }

    let secrets = if check_secrets {
        parameters_secrets(&engine.collection(), identifier, &parameters)
    } else {
        Vec::new()
    };

    let mut result = engine.genesis(&identifier, parameters);
    if result.is_success() && !secrets.is_empty() {
        result = result.and(engine.check_secrets(secrets).await);
    }
    let interruption;
    if result.is_failure() {
        if let Some(launched) = signal_launched {
            launched(Err("Failed to launch engine".into())).await;
        }
        return result.and(LogicResult::new_success(None));
    } else {
        if let Some(launched) = signal_launched {
            launched(Ok(())).await;
        }
        interruption = live_until_interrupted(&engine, INTERRUPTION_GRACE).await;
        engine.end().await;
        if let Some(ended) = signal_ended {
            ended().await;
        }
    }

    match interruption {
        // Stopped tracks never close the logs, so writing them out cannot be fully awaited.
        Some(Interruption::Stopped(_)) => {
            #[cfg(not(target_os = "unknown"))]
            smol::future::or(
                async { while let Some(_) = monitoring.next().await {} },
                async {
                    smol::Timer::after(STOPPED_FLUSH_TIMEOUT).await;
                },
            )
            .await;
        }
        _ => while let Some(_) = monitoring.next().await {},
    }

    LogicResult::new_success(interruption)
}

/// Gives the secrets found in the launch parameters of `identifier`, defaults included.
fn parameters_secrets(
    collection: &Collection,
    identifier: &Identifier,
    parameters: &HashMap<String, Value>,
) -> Vec<(String, Secret)> {
    fn find(name: &str, value: &Value, secrets: &mut Vec<(String, Secret)>) {
        match value {
            Value::Secret(secret) => secrets.push((name.to_string(), secret.clone())),
            Value::Vec(values) => values.iter().for_each(|value| find(name, value, secrets)),
            Value::Option(Some(value)) => find(name, value, secrets),
            _ => {}
        }
    }

    let mut secrets = Vec::new();
    if let Some(Entry::Treatment(treatment)) = collection.get(&identifier.into()) {
        for (name, parameter) in treatment.parameters() {
            if let Some(value) = parameters.get(name).or(parameter.default().as_ref()) {
                find(name, value, &mut secrets);
            }
        }
    }
    secrets
}

/// Time given to running tracks to finish once the process is interrupted.
pub const INTERRUPTION_GRACE: std::time::Duration = std::time::Duration::from_secs(10);

/// Time given to write logs and reports out once running tracks were stopped.
#[cfg(not(target_os = "unknown"))]
const STOPPED_FLUSH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

/// Task following a running engine, such as one writing its logs.
#[cfg(not(target_os = "unknown"))]
type Monitoring = smol::Task<()>;
/// Task following a running engine, none run in WebAssembly yet.
#[cfg(target_os = "unknown")]
type Monitoring = core::pin::Pin<Box<dyn core::future::Future<Output = ()> + Send>>;

pub fn core_config() -> LoadingConfig {
    LoadingConfig {
        core_packages: core_packages(),
        search_locations: Vec::new(),
        raw_elements: Vec::new(),
    }
}

pub fn core_packages() -> Vec<Arc<dyn Package>> {
    #[allow(unused_mut)]
    let mut packages = Vec::new();
    packages.push(std_mel::__mel_package::package());

    #[cfg(feature = "audio-mel")]
    packages.push(audio_mel::__mel_package::package());
    #[cfg(feature = "cicd-mel")]
    packages.push(cicd_mel::__mel_package::package());
    #[cfg(feature = "compression-mel")]
    packages.push(compression_mel::__mel_package::package());
    #[cfg(feature = "crypto-mel")]
    packages.push(crypto_mel::__mel_package::package());
    #[cfg(feature = "distrib-mel")]
    packages.push(distrib_mel::__mel_package::package());
    #[cfg(feature = "encoding-mel")]
    packages.push(encoding_mel::__mel_package::package());
    #[cfg(feature = "fs-mel")]
    packages.push(fs_mel::__mel_package::package());
    #[cfg(feature = "http-mel")]
    packages.push(http_mel::__mel_package::package());
    #[cfg(feature = "javascript-mel")]
    packages.push(javascript_mel::__mel_package::package());
    #[cfg(feature = "json-mel")]
    packages.push(json_mel::__mel_package::package());
    #[cfg(feature = "ml-mel")]
    packages.push(ml_mel::__mel_package::package());
    #[cfg(feature = "net-mel")]
    packages.push(net_mel::__mel_package::package());
    #[cfg(feature = "process-mel")]
    packages.push(process_mel::__mel_package::package());
    #[cfg(feature = "record-mel")]
    packages.push(record_mel::__mel_package::package());
    #[cfg(feature = "regex-mel")]
    packages.push(regex_mel::__mel_package::package());
    #[cfg(feature = "sql-mel")]
    packages.push(sql_mel::__mel_package::package());
    #[cfg(feature = "vault-mel")]
    packages.push(vault_mel::__mel_package::package());
    #[cfg(feature = "work-mel")]
    packages.push(work_mel::__mel_package::package());

    packages
}

pub async fn display_logs(receiver: Receiver<Log>) {
    while let Ok(log) = receiver.recv().await {
        display_log(&log);
    }
}

fn display_log(log: &Log) {
    match log.level {
        Level::Error => {
            println!(
                "[{}] {}: {}: {}",
                log.timestamp
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                "error".bold().red(),
                log.label,
                log.message
            )
        }
        Level::Warning => {
            println!(
                "[{}] {}: {}: {}",
                log.timestamp
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                "warning".bold().yellow(),
                log.label,
                log.message
            )
        }
        Level::Info => {
            println!(
                "[{}] {}: {}: {}",
                log.timestamp
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                "info".bold().blue(),
                log.label,
                log.message
            )
        }
        Level::Debug => {
            println!(
                "[{}] {}: {}: {}",
                log.timestamp
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                "debug".bold().purple(),
                log.label,
                log.message
            )
        }
        Level::Trace => {
            println!(
                "[{}] {}: {}: {}",
                log.timestamp
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                "trace".bold().dimmed(),
                log.label,
                log.message
            )
        }
    }
}

// TODO for WASM
#[cfg(not(target_os = "unknown"))]
pub async fn write_logs(path: PathBuf, receiver: Receiver<Log>) {
    if let Some(parent) = path.parent() {
        let _ = smol::fs::create_dir_all(parent).await;
    }

    if let Ok(log_file) = smol::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .await
    {
        let mut log_file = BufWriter::new(log_file);

        while let Ok(log) = receiver.recv().await {
            let line = format!(
                "[{}] {}: {}: {}\n",
                log.timestamp
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                log.level,
                log.label,
                log.message,
            );
            let _ = log_file.write(line.as_bytes()).await;
            // Flushed on every line rather than only once the whole run ends: this file is
            // meant to be readable live (e.g. `tail -f`) while a run is in progress, and
            // `BufWriter`'s default buffer only fills - and becomes visible on disk - after
            // many lines, which on sparse early output can silently sit unflushed for minutes.
            let _ = log_file.flush().await;
        }
    }
}

// TODO for WASM
#[cfg(not(target_os = "unknown"))]
pub async fn write_debug(path: PathBuf, receiver: Receiver<Event>) {
    if let Some(parent) = path.parent() {
        let _ = smol::fs::create_dir_all(parent).await;
    }

    if let Ok(debug_file) = smol::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .await
    {
        let mut debug_file = BufWriter::new(debug_file);
        let mut first = true;
        let _ = debug_file.write("[".as_bytes()).await;
        while let Ok(debug) = receiver.recv().await {
            if !first {
                let _ = debug_file.write(",".as_bytes()).await;
            } else {
                first = false;
            }
            let event = melodium_share::Event::from(&debug);
            let line = serde_json::to_string(&event)
                .unwrap_or_else(|_| "\"<failed to serialize debug event>\"".to_string());
            let _ = debug_file.write(line.as_bytes()).await;
            // Flushed on every event rather than only once the whole run ends: see the
            // matching comment in `write_logs` - the file is meant to reflect what has
            // happened so far while the run is still in progress.
            let _ = debug_file.flush().await;
        }
        let _ = debug_file.write("]".as_bytes()).await;

        let _ = debug_file.flush().await;
    }
}

const DEFAULT_REPORT_CHANNEL_CAPACITY: usize = 200_000;

/// Bounded as a last-resort safety net: `report_logs`/`report_debug` (see
/// libs/work-mel/src/reporting.rs) now always drain their input promptly regardless of how
/// the reporting endpoint is behaving, so this should stay far from full in practice. It
/// exists in case that invariant is ever broken again, so a stuck consumer degrades to
/// briefly slowing down log emission rather than growing without bound. Overridable through
/// `MELODIUM_REPORT_CHANNEL_CAPACITY`.
#[cfg(not(target_os = "unknown"))]
#[cfg(feature = "work-mel")]
fn report_channel_capacity() -> usize {
    static CAPACITY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CAPACITY.get_or_init(|| {
        std::env::var("MELODIUM_REPORT_CHANNEL_CAPACITY")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_REPORT_CHANNEL_CAPACITY)
    })
}

// TODO for WASM
#[cfg(not(target_os = "unknown"))]
#[cfg(feature = "work-mel")]
pub async fn api_report(
    enable_reports: bool,
    enable_status: bool,
    mode: work_mel::api::ModeRequest,
    tags: Option<Vec<String>>,
) -> (
    async_channel::Sender<melodium_share::ProgramDump>,
    async_channel::Sender<Log>,
    async_channel::Sender<Event>,
    smol::Task<()>,
    work_mel::reporting::StatusReporting,
) {
    let (program_dump_sender, program_dump_receiver) = async_channel::bounded(1);
    let (logs_report_sender, logs_report_receiver) =
        async_channel::bounded(report_channel_capacity());
    let (debug_report_sender, debug_report_receiver) =
        async_channel::bounded(report_channel_capacity());

    let reporting_request = work_mel::reporting::ReportingRequest {
        run_id: *melodium_engine::execution_run_id(),
        group_id: *melodium_engine::execution_group_id(),
    };
    let reporting = work_mel::reporting::request_reporting(
        enable_reports,
        enable_status,
        reporting_request,
        &melodium_common::descriptor::Version::parse(VERSION).unwrap(),
        mode,
        tags,
    )
    .await;
    let mut join_program_dump = None;
    let mut join_logs_report = None;
    let mut join_debug_report = None;
    let mut status_reporting = work_mel::reporting::StatusReporting {
        launched: None,
        ended: None,
    };
    let reported = reporting.is_ok();
    match reporting {
        Ok((reporting, status)) => {
            status_reporting = status;
            // What the run runs is told whenever something of it is reported, the program
            // dump being uploaded only if the API asks for it.
            if enable_reports || enable_status {
                let program_specs = reporting.program;
                join_program_dump = Some(smol::spawn(async move {
                    if let Ok(program_dump) = program_dump_receiver.recv().await {
                        work_mel::reporting::report_program(program_specs, program_dump).await
                    }
                }))
            } else {
                program_dump_sender.close();
            }
            if let Some(logs_specs) = reporting.logs {
                join_logs_report = Some(smol::spawn(async move {
                    work_mel::reporting::report_logs(logs_specs, logs_report_receiver).await
                }));
            } else {
                logs_report_sender.close();
            }
            if let Some(debug_specs) = reporting.debug {
                join_debug_report = Some(smol::spawn(async move {
                    work_mel::reporting::report_debug(debug_specs, debug_report_receiver).await
                }));
            } else {
                debug_report_sender.close();
            }
        }
        Err(error) => {
            eprintln!("Failed to request reporting: {error}");
        }
    }

    // Usage is sampled for runs reporting anything, until their end is told.
    if reported && (enable_reports || enable_status) {
        if let Some(sampler) = work_mel::metrics::start() {
            let ended = status_reporting.ended.take();
            status_reporting.ended = Some(Box::new(move || {
                // Only telling once awaited.
                let ending = ended.map(|ended| ended());
                Box::pin(async move {
                    // Before the end of the run, after which its machine may be released.
                    sampler.stop().await;
                    if let Some(ending) = ending {
                        ending.await;
                    }
                })
            }));
        }
    }

    let full_join = smol::spawn(async move {
        if let Some(join) = join_program_dump {
            let _ = join.await;
        }
        if let Some(join) = join_logs_report {
            let _ = join.await;
        }
        if let Some(join) = join_debug_report {
            let _ = join.await;
        }
    });

    (
        program_dump_sender,
        logs_report_sender,
        debug_report_sender,
        full_join,
        status_reporting,
    )
}
