use crate::api::{DistributionResponse, LocalEnd, LocalLaunched, ModeRequest, Request};
#[cfg(feature = "real")]
use crate::http::{self, CLIENT};
use async_channel::Receiver;
#[cfg(feature = "real")]
use async_channel::TrySendError;
#[cfg(feature = "real")]
use async_compat::Compat;
use core::sync::atomic::{AtomicBool, Ordering};
use melodium_core::common::{descriptor::Version, executive::Log};
use std::collections::HashMap;

pub use melodium_api_types::{
    ExecutionReporting as Reporting, ExecutionReportingChunks as ReportingChunks,
    ExecutionReportingProgramDetails as ReportingProgramDetails,
    ExecutionReportingPushSpecs as PushSpecs, ExecutionReportingRequest as ReportingRequest,
};

pub struct StatusReporting {
    pub launched: Option<
        Box<
            dyn FnOnce(
                Result<(), String>,
            )
                -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>,
        >,
    >,
    pub ended: Option<
        Box<dyn FnOnce() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>>,
    >,
}

pub(crate) static REPORTS_ENABLED: AtomicBool = AtomicBool::new(false);
pub(crate) static STATUS_ENABLED: AtomicBool = AtomicBool::new(false);
static REQUESTED: AtomicBool = AtomicBool::new(false);

/// Whether this run was asked to be reported, even if it could not be.
#[cfg(feature = "real")]
pub(crate) fn requested() -> bool {
    REQUESTED.load(Ordering::Relaxed)
}

// Reqwest retry doesn't currently match our needs: multipart form & agnostic host
const REQUESTS_RETRY: u32 = 3;

#[cfg(feature = "real")]
pub async fn request_reporting(
    enable_reports: bool,
    enable_status: bool,
    request: ReportingRequest,
    version: &Version,
    mode: ModeRequest,
    tags: Option<Vec<String>>,
) -> Result<(Reporting, StatusReporting), String> {
    REQUESTED.store(enable_reports || enable_status, Ordering::Relaxed);
    let api = std::sync::Arc::new(http::api(crate::API_URL.as_str(), api_token()).await?);

    if enable_status {
        use crate::API_TAGS;

        STATUS_ENABLED.store(true, Ordering::Relaxed);
        let mut all_tags = API_TAGS.as_ref().cloned().unwrap_or_default();
        all_tags.extend(tags.unwrap_or_default());
        let started = Compat::new(api.execution_run_start(&Request {
            config: None,
            id: Some(request.run_id),
            organization_id: None,
            edition: None,
            version: version.to_string(),
            mode,
            max_duration: None,
            memory: None,
            cpu: None,
            storage: None,
            arch: None,
            system: Default::default(),
            gpu: None,
            volumes: vec![],
            containers: vec![],
            service_containers: vec![],
            tags: all_tags,
            group_id: Some(request.group_id),
            parent_id: None,
            local_exec: true,
            source: None,
            cache_scope: None,
        }))
        .await;
        match started {
            Ok(_) => {}
            // A run already started is fine.
            Err(melodium_api_client::ApiError::HttpError { status, .. })
                if status == reqwest::StatusCode::CONFLICT => {}
            Err(error) => return Err(http::describe(error)),
        }
    }

    let mut reporting = Reporting {
        run_id: request.run_id,
        group_id: request.group_id,
        dashboard: None,
        logs: None,
        debug: None,
        program: None,
    };
    if enable_reports {
        REPORTS_ENABLED.store(true, Ordering::Relaxed);
        reporting = Compat::new(api.execution_report_request(&request))
            .await
            .map_err(http::describe)?;
    }

    let mut status_reporting = StatusReporting {
        launched: None,
        ended: None,
    };
    if enable_status {
        let run_id = request.run_id.clone();
        let launched_api = api.clone();
        status_reporting.launched = Some(Box::new(move |result| {
            Box::pin(async move {
                let _ = Compat::new(launched_api.execution_run_launched(&match result {
                    Ok(_) => LocalLaunched {
                        run_id,
                        response: DistributionResponse::Started(None),
                    },
                    Err(err) => LocalLaunched {
                        run_id,
                        response: DistributionResponse::Error(vec![err]),
                    },
                }))
                .await;
            })
        }));
        status_reporting.ended = Some(Box::new(move || {
            Box::pin(async move {
                let _ = Compat::new(api.execution_run_ended(&LocalEnd {
                    run_id,
                    result: crate::api::DistributionResult::Success(None),
                }))
                .await;
            })
        }));
    }

    Ok((reporting, status_reporting))
}

#[cfg(feature = "mock")]
pub async fn request_reporting(
    enable_reports: bool,
    enable_status: bool,
    request: ReportingRequest,
    version: &Version,
    mode: ModeRequest,
    tags: Option<Vec<String>>,
) -> Result<(Reporting, StatusReporting), String> {
    Err("Mock mode".to_string())
}

const DEFAULT_REPORT_BATCH_SIZE: usize = 5000;
const DEFAULT_REPORT_BATCH_INTERVAL_SECS: u64 = 5;
const DEFAULT_REPORT_MAX_PENDING_BATCHES: usize = 4;

/// How many logs/debug events are batched together before being handed off for upload,
/// whichever of `report_batch_size`/`report_batch_interval` is reached first. Overridable
/// through `MELODIUM_REPORT_BATCH_SIZE`.
#[cfg(feature = "real")]
fn report_batch_size() -> usize {
    static SIZE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *SIZE.get_or_init(|| {
        std::env::var("MELODIUM_REPORT_BATCH_SIZE")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_REPORT_BATCH_SIZE)
    })
}

/// Maximum time a batch is left accumulating before being handed off for upload even if
/// `report_batch_size` hasn't been reached. Overridable through
/// `MELODIUM_REPORT_BATCH_INTERVAL_SECS`.
#[cfg(feature = "real")]
fn report_batch_interval() -> std::time::Duration {
    static INTERVAL: std::sync::OnceLock<std::time::Duration> = std::sync::OnceLock::new();
    *INTERVAL.get_or_init(|| {
        std::time::Duration::from_secs(
            std::env::var("MELODIUM_REPORT_BATCH_INTERVAL_SECS")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(DEFAULT_REPORT_BATCH_INTERVAL_SECS),
        )
    })
}

// How many completed batches (~`report_batch_size` logs each) can be queued up waiting to
// reach the S3 endpoint before newly-completed batches get dropped instead of queued. This
// bounds worst-case memory to roughly `report_max_pending_batches` * one batch, instead of
// growing without limit for as long as the endpoint stays unreachable: a batch stuck
// retrying (or a backlog of batches behind it) must never make the loop below stop draining
// `logs`/`events`, since that channel is fed by every running treatment with no backpressure
// of its own. Overridable through `MELODIUM_REPORT_MAX_PENDING_BATCHES`.
#[cfg(feature = "real")]
fn report_max_pending_batches() -> usize {
    static MAX: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *MAX.get_or_init(|| {
        std::env::var("MELODIUM_REPORT_MAX_PENDING_BATCHES")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_REPORT_MAX_PENDING_BATCHES)
    })
}

#[cfg(feature = "real")]
pub async fn report_logs(specs: PushSpecs, logs: Receiver<Log>) {
    let chunks_update_uri = format!(
        "{api_url}/execution/report/run/{run_id}/logs/chunks",
        api_url = crate::API_URL.as_str(),
        run_id = melodium_engine::execution_run_id().to_string()
    );

    let (uri, fields, path) = match specs {
        PushSpecs::PresignedPostS3 { uri, fields, path } => (uri, fields, path),
        _ => return,
    };

    // Uploading (including the retries in `send_logs_to_s3`) runs in its own task, so a
    // slow or repeatedly failing upload never blocks draining `logs` below. Batches are
    // uploaded one at a time, in order, so `batch_index`/`chunks_update` stay a correct,
    // gapless count of what's actually on S3.
    let max_pending_batches = report_max_pending_batches();
    let batch_size = report_batch_size();
    let (pending_tx, pending_rx) = async_channel::bounded::<Vec<Log>>(max_pending_batches);
    let uploader = smol::spawn(async move {
        let mut batch_index: u128 = 0;
        while let Ok(batch) = pending_rx.recv().await {
            let mut fields = fields.clone();
            fields.insert("key".to_string(), format!("{path}/logs_{batch_index}.json"));

            match Compat::new(send_logs_to_s3(&uri, fields, &batch)).await {
                Ok(()) => {
                    batch_index += 1;
                    if let Err(err) =
                        Compat::new(chunks_update(&chunks_update_uri, batch_index)).await
                    {
                        eprintln!("Failed to send logs chunk to API: {err}");
                    }
                }
                Err(err) => {
                    eprintln!(
                        "Failed to send a batch of {} logs to S3, dropping it: {err}",
                        batch.len()
                    );
                }
            }
        }
    });

    let mut buffer_logs = Vec::with_capacity(batch_size);
    let mut timestamp = std::time::SystemTime::now();
    let mut dropped: u64 = 0;
    while let Ok(log) = logs.recv().await {
        buffer_logs.push(log);
        if buffer_logs.len() >= batch_size
            || timestamp.elapsed().unwrap_or_default() >= report_batch_interval()
        {
            let batch = std::mem::replace(&mut buffer_logs, Vec::with_capacity(batch_size));
            if let Err(TrySendError::Full(batch)) = pending_tx.try_send(batch) {
                dropped += batch.len() as u64;
                eprintln!(
                    "Dropping {} logs ({dropped} total so far): {max_pending_batches} batches already waiting to reach the reporting endpoint",
                    batch.len()
                );
            }
            timestamp = std::time::SystemTime::now();
        }
    }
    // Worth blocking on for this last one: no more producers are coming, so there is no
    // draining left to protect, and a plain `send` gives the final batch its best chance
    // of actually reaching the uploader instead of being dropped for an already-full queue.
    if !buffer_logs.is_empty() {
        let _ = pending_tx.send(buffer_logs).await;
    }
    drop(pending_tx);
    let _ = uploader.await;
}
#[cfg(feature = "mock")]
pub async fn report_logs(specs: PushSpecs, logs: Receiver<Log>) {}

#[cfg(feature = "real")]
pub async fn report_debug(specs: PushSpecs, events: Receiver<melodium_engine::debug::Event>) {
    let chunks_update_uri = format!(
        "{api_url}/execution/report/run/{run_id}/debug/chunks",
        api_url = crate::API_URL.as_str(),
        run_id = melodium_engine::execution_run_id().to_string()
    );

    let (uri, fields, path) = match specs {
        PushSpecs::PresignedPostS3 { uri, fields, path } => (uri, fields, path),
        _ => return,
    };

    // See report_logs: uploading runs in its own task so it can never block draining
    // `events` below, and batches are still uploaded one at a time, in order.
    let max_pending_batches = report_max_pending_batches();
    let batch_size = report_batch_size();
    let (pending_tx, pending_rx) =
        async_channel::bounded::<Vec<melodium_share::Event>>(max_pending_batches);
    let uploader = smol::spawn(async move {
        let mut batch_index: u128 = 0;
        while let Ok(batch) = pending_rx.recv().await {
            let mut fields = fields.clone();
            fields.insert(
                "key".to_string(),
                format!("{path}/debug_{batch_index}.json"),
            );

            match Compat::new(send_debug_to_s3(&uri, fields, &batch)).await {
                Ok(()) => {
                    batch_index += 1;
                    if let Err(err) =
                        Compat::new(chunks_update(&chunks_update_uri, batch_index)).await
                    {
                        eprintln!("Failed to send debug chunk to API: {err}");
                    }
                }
                Err(err) => {
                    eprintln!(
                        "Failed to send a batch of {} debug events to S3, dropping it: {err}",
                        batch.len()
                    );
                }
            }
        }
    });

    let mut buffer_events = Vec::with_capacity(batch_size);
    let mut timestamp = std::time::SystemTime::now();
    let mut dropped: u64 = 0;
    while let Ok(event) = events.recv().await {
        buffer_events.push(melodium_share::Event::from(&event));
        if buffer_events.len() >= batch_size
            || timestamp.elapsed().unwrap_or_default() >= report_batch_interval()
        {
            let batch = std::mem::replace(&mut buffer_events, Vec::with_capacity(batch_size));
            if let Err(TrySendError::Full(batch)) = pending_tx.try_send(batch) {
                dropped += batch.len() as u64;
                eprintln!(
                    "Dropping {} debug events ({dropped} total so far): {max_pending_batches} batches already waiting to reach the reporting endpoint",
                    batch.len()
                );
            }
            timestamp = std::time::SystemTime::now();
        }
    }
    if !buffer_events.is_empty() {
        let _ = pending_tx.send(buffer_events).await;
    }
    drop(pending_tx);
    let _ = uploader.await;
}
#[cfg(feature = "mock")]
pub async fn report_debug(specs: PushSpecs, events: Receiver<melodium_engine::debug::Event>) {}

/// Reports what the run runs: its entrypoint and parameters to the API, then the program dump to
/// `specs`, if the API asks for it.
#[cfg(feature = "real")]
pub async fn report_program(specs: Option<PushSpecs>, program: melodium_share::ProgramDump) {
    if let Err(err) = report_program_details(&program).await {
        eprintln!("Failed to report program details: {err}");
    }
    match specs {
        Some(PushSpecs::PresignedPutS3 { uri, headers }) => {
            let client = match CLIENT.as_ref() {
                Ok(client) => client,
                Err(err) => {
                    eprintln!("Failed to create HTTP client: {err}");
                    return;
                }
            };

            let request = client.put(&uri);
            let request = headers
                .into_iter()
                .fold(request, |req, (key, value)| req.header(key, value));
            match Compat::new(request.body(serde_json::to_vec(&program).unwrap()).send()).await {
                Ok(response) => {
                    if !response.status().is_success() {
                        eprintln!(
                            "Failed to upload program dump: Server responded with status code {}",
                            response.status()
                        );
                    }
                }
                Err(err) => eprintln!("Failed to upload program dump: {err}"),
            }
        }
        _ => {}
    }
}
#[cfg(feature = "mock")]
pub async fn report_program(specs: Option<PushSpecs>, program: melodium_share::ProgramDump) {}

#[cfg(feature = "real")]
async fn report_program_details(program: &melodium_share::ProgramDump) -> Result<(), String> {
    let api = http::api(crate::API_URL.as_str(), api_token()).await?;
    Compat::new(api.execution_report_run_program_details(
        melodium_engine::execution_run_id(),
        &ReportingProgramDetails {
            run_id: melodium_engine::execution_run_id().clone(),
            group_id: melodium_engine::execution_group_id().clone(),
            entrypoint: program.entrypoint.clone(),
            parameters: program.parameters.clone(),
        },
    ))
    .await
    .map(|_| ())
    .map_err(http::describe)
}

/// The token of the API, from `MELODIUM_API_TOKEN`: empty when there is none, the API refusing it.
#[cfg(feature = "real")]
fn api_token() -> &'static str {
    crate::API_TOKEN
        .as_ref()
        .map(|token| token.as_str())
        .unwrap_or("")
}

/// Authorization to the API, from `MELODIUM_API_TOKEN`.
#[cfg(feature = "real")]
pub(crate) fn authorization() -> String {
    format!(
        "Bearer {api_token}",
        api_token = crate::API_TOKEN
            .as_ref()
            .map(|token| token.as_str())
            .unwrap_or(&"")
    )
}

#[cfg(feature = "real")]
async fn send_logs_to_s3(
    uri: &str,
    fields: HashMap<String, String>,
    logs: &Vec<Log>,
) -> Result<(), String> {
    let mut result = Ok(());
    for _ in 0..REQUESTS_RETRY {
        let mut form = reqwest::multipart::Form::new();
        for (key, value) in &fields {
            form = form.text(key.clone(), value.clone());
        }

        form = form.part(
            "file",
            reqwest::multipart::Part::bytes(serde_json::to_vec(logs).unwrap())
                .file_name("logs.json")
                .mime_str("application/json")
                .unwrap(),
        );

        result = match CLIENT.as_ref()?.post(uri).multipart(form).send().await {
            Ok(response) if response.status().is_success() => Ok(()),
            Ok(response) => {
                let status = response.status();
                let body = response.text().await.unwrap_or_default();
                Err(format!("server responded {status}: {body}"))
            }
            Err(err) => Err(err.to_string()),
        };

        if result.is_ok() {
            break;
        }
    }

    result
}

#[cfg(feature = "real")]
async fn send_debug_to_s3(
    uri: &str,
    fields: HashMap<String, String>,
    events: &Vec<melodium_share::Event>,
) -> Result<(), String> {
    let mut result = Ok(());
    for _ in 0..REQUESTS_RETRY {
        let mut form = reqwest::multipart::Form::new();
        for (key, value) in &fields {
            form = form.text(key.clone(), value.clone());
        }

        form = form.part(
            "file",
            reqwest::multipart::Part::bytes(serde_json::to_vec(events).unwrap())
                .file_name("debug.json")
                .mime_str("application/json")
                .unwrap(),
        );

        result = match CLIENT.as_ref()?.post(uri).multipart(form).send().await {
            Ok(response) if response.status().is_success() => Ok(()),
            Ok(response) => {
                let status = response.status();
                let body = response.text().await.unwrap_or_default();
                Err(format!("server responded {status}: {body}"))
            }
            Err(err) => Err(err.to_string()),
        };
        if result.is_ok() {
            break;
        }
    }

    result
}

#[cfg(feature = "real")]
async fn chunks_update(uri: &str, chunks: u128) -> Result<(), String> {
    let mut result = Ok(());
    for _ in 0..REQUESTS_RETRY {
        result = CLIENT
            .as_ref()?
            .post(uri)
            .bearer_auth(
                crate::API_TOKEN
                    .as_ref()
                    .map(|token| token.as_str())
                    .unwrap_or(&""),
            )
            .header("Content-Type", "application/json")
            .body(serde_json::to_string(&ReportingChunks { chunks }).unwrap())
            .send()
            .await
            .map(|_| ())
            .map_err(|err| err.to_string());

        if result.is_ok() {
            break;
        }
    }

    result
}
