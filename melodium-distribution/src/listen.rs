use crate::error::DistributionResult;
use crate::framing::max_batch_chunk_bytes;
use crate::protocol::Protocol;
use crate::{messages, messages::*, VERSION};

/// Time given to running tracks to finish once the process is interrupted.
const INTERRUPTION_GRACE: Duration = Duration::from_secs(10);
use async_channel::{bounded, Sender};
use async_lock::{Barrier, Mutex as AsyncMutex, RwLock as AsyncRwLock};
use core::sync::atomic::{AtomicBool, Ordering};
use core::time::Duration;
use futures::future::Either;
use futures::io::{AsyncRead as Read, AsyncWrite as Write};
use futures::stream::{unfold, FuturesUnordered};
use futures::{pin_mut, select, FutureExt, StreamExt};
use futures_rustls::server::TlsStream;
use futures_rustls::TlsAcceptor;
use melodium_common::executive::{Level, Log, SecretSource};
use melodium_common::{
    descriptor::{Entry, Identifier, Model as CommonModel, Treatment as CommonTreatment, Version},
    executive::ResultStatus,
};
use melodium_engine::debug::{DebugLevel, Event};
use melodium_engine::descriptor::{Model, Treatment};
use melodium_engine::execution_group_id;
use melodium_engine::interruption::live_until_interrupted;
use melodium_loader::Loader;
use melodium_share::{
    ProgramDump, SharingError, SharingResult, TransmissionValue as WireTransmissionValue,
};
use smol::net::{SocketAddr, TcpListener};
use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{Arc, OnceLock},
};
use uuid::Uuid;

const CERTIFICATE_CHAIN: &[u8] = include_bytes!("../melodium-chain.pem");
const LOCALHOST_KEY: &[u8] = include_bytes!("../melodium-localhost.key.pem");
const DEFAULT_TEARDOWN_TIMEOUT_SECS: u64 = 60;
/// Number of attempts made to send a keepalive `Probe` before treating the connection as
/// genuinely dead. See the comment at the probe retry loop for why a single failure isn't
/// trusted on its own.
const PROBE_RETRY_ATTEMPTS: u32 = 3;
/// Delay between probe retry attempts.
const PROBE_RETRY_DELAY: Duration = Duration::from_secs(2);

/// Time a pending connection has to complete its TLS handshake and to send its
/// ask of distribution, before it is closed and the listener goes on waiting.
/// A client opening TCP without speaking - a port scanner, a health check, a
/// stalled peer - then never holds the listener until `--wait` runs out.
/// Overridable through `MELODIUM_DIST_HANDSHAKE_TIMEOUT_SECS`, mainly so tests
/// can exercise it without waiting.
const DEFAULT_HANDSHAKE_TIMEOUT_SECS: u64 = 10;

/// Timeout given to each pending connection for its handshake and first message.
fn handshake_timeout() -> Duration {
    static HANDSHAKE_TIMEOUT: OnceLock<Duration> = OnceLock::new();
    *HANDSHAKE_TIMEOUT.get_or_init(|| {
        std::env::var("MELODIUM_DIST_HANDSHAKE_TIMEOUT_SECS")
            .ok()
            .and_then(|value| value.parse().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(DEFAULT_HANDSHAKE_TIMEOUT_SECS))
    })
}

/// Callback told, once the distribution launched, whether the launch succeeded.
type LaunchedCallback =
    Box<dyn FnOnce(Result<(), String>) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>>>;

/// Callback told once the launched distribution is genuinely over.
type EndedCallback = Box<dyn FnOnce() -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>>>;

/// Everything the connection claiming the distribution needs to launch it.
///
/// Given to the listener as a whole, it is taken by the first connection whose
/// ask of distribution is valid and accepted; the other ones never touch it.
struct Launch {
    loader: Loader,
    secret_sources: Vec<(String, Arc<dyn SecretSource>)>,
    max_duration: Option<Duration>,
    debug_senders: Vec<Sender<Event>>,
    debug_level: Option<DebugLevel>,
    program_dump_sender: Option<Sender<ProgramDump>>,
    launched: Option<LaunchedCallback>,
    ended: Option<EndedCallback>,
}

/// Gives the output of `future`, or an error if it takes longer than `duration`.
async fn timeout<T>(duration: Duration, future: impl Future<Output = T>) -> Result<T, ()> {
    smol::future::or(async { Ok(future.await) }, async {
        smol::Timer::after(duration).await;
        Err(())
    })
    .await
}

/// Grace period, after the distributed engine and connection are expected to
/// be done, before forcing teardown of the connection and log/debug channels.
/// Overridable through `MELODIUM_DIST_TEARDOWN_TIMEOUT_SECS`, mainly to allow
/// tests to exercise this safety net without waiting a full minute.
fn teardown_timeout() -> Duration {
    static TEARDOWN_TIMEOUT: OnceLock<Duration> = OnceLock::new();
    *TEARDOWN_TIMEOUT.get_or_init(|| {
        std::env::var("MELODIUM_DIST_TEARDOWN_TIMEOUT_SECS")
            .ok()
            .and_then(|value| value.parse().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(DEFAULT_TEARDOWN_TIMEOUT_SECS))
    })
}

const DEFAULT_LOG_CHANNEL_CAPACITY: usize = 256;

/// Bound on how many `Log` events may be queued for this connection's log listener before the
/// engine's own log fan-out task (which awaits each listener's `send`) starts waiting on it.
/// That wait only stalls log/debug *delivery* for this connection, never treatment execution -
/// see the log/debug listener setup below for why. Overridable through
/// `MELODIUM_DIST_LOG_CHANNEL_CAPACITY`.
fn log_channel_capacity() -> usize {
    static CAPACITY: OnceLock<usize> = OnceLock::new();
    *CAPACITY.get_or_init(|| {
        std::env::var("MELODIUM_DIST_LOG_CHANNEL_CAPACITY")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_LOG_CHANNEL_CAPACITY)
    })
}

const DEFAULT_DEBUG_CHANNEL_CAPACITY: usize = 256;

/// Same rationale as `log_channel_capacity`, for debug events. Overridable through
/// `MELODIUM_DIST_DEBUG_CHANNEL_CAPACITY`.
fn debug_channel_capacity() -> usize {
    static CAPACITY: OnceLock<usize> = OnceLock::new();
    *CAPACITY.get_or_init(|| {
        std::env::var("MELODIUM_DIST_DEBUG_CHANNEL_CAPACITY")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_DEBUG_CHANNEL_CAPACITY)
    })
}

const DEFAULT_MAX_CONCURRENT_MESSAGES: usize = 64;

/// Upper bound on how many incoming protocol messages may be decoded and awaiting handling at
/// once for a single connection. Without this, a fast peer (or a locally slow consumer) lets
/// the message-read loop keep decoding indefinitely, piling up in-memory message payloads with
/// no back-pressure back to the socket. Once this many handlers are in flight, the read loop
/// stops pulling new messages until one finishes - so a slow consumer now visibly throttles the
/// connection's read side instead of growing memory. Overridable through
/// `MELODIUM_DIST_MAX_CONCURRENT_MESSAGES`.
///
/// Shared between the server's message loop here and the client's in `distrib-mel` (which
/// mirrors this same dispatch pattern), so `pub` and re-exported from the crate root — one
/// setting governs the same policy on both sides of the connection.
pub fn max_concurrent_messages() -> usize {
    static LIMIT: OnceLock<usize> = OnceLock::new();
    *LIMIT.get_or_init(|| {
        std::env::var("MELODIUM_DIST_MAX_CONCURRENT_MESSAGES")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_MAX_CONCURRENT_MESSAGES)
            .max(1)
    })
}

/// Returns `true` if the run actually launched and went through its lifecycle; `false` if
/// launch never happened. `ended`, if given, is called once that lifecycle is genuinely over
/// (protocol/engine teardown complete), before this function returns - mirroring how the
/// caller's own logs/debug monitoring is drained afterward, so a caller reporting run status
/// downstream (e.g. to an API) sees "ended" exactly when this connection's work is done, not
/// deferred behind unrelated bookkeeping.
pub async fn launch_listen(
    bind: SocketAddr,
    certificate_chain: &[u8],
    key: &[u8],
    version: &Version,
    expect_key: Uuid,
    emit_key: Uuid,
    loader: Loader,
    secret_sources: Vec<(String, Arc<dyn SecretSource>)>,
    wait_for: Option<Duration>,
    max_duration: Option<Duration>,
    logs_senders: Vec<Sender<Log>>,
    debug_senders: Vec<Sender<Event>>,
    debug_level: Option<DebugLevel>,
    program_dump_sender: Option<Sender<ProgramDump>>,
    launched: Option<LaunchedCallback>,
    ended: Option<EndedCallback>,
) -> bool {
    let acceptor = match acceptor(certificate_chain, key) {
        Ok(acceptor) => acceptor,
        Err(err) => {
            return not_listening(
                &logs_senders,
                launched,
                format!("Cannot use the TLS certificate and key: {err}"),
            )
            .await;
        }
    };
    let listener = match TcpListener::bind(bind).await {
        Ok(listener) => listener,
        Err(err) => {
            return not_listening(
                &logs_senders,
                launched,
                format!("Cannot listen on {bind}: {err}"),
            )
            .await;
        }
    };

    listen_loop(
        listener,
        Some(acceptor),
        true,
        version.clone(),
        expect_key,
        emit_key,
        loader,
        secret_sources,
        wait_for,
        max_duration,
        logs_senders,
        debug_senders,
        debug_level,
        program_dump_sender,
        launched,
        ended,
    )
    .await
}

/// Accepts connections until one completes its TLS handshake and sends a valid, accepted
/// ask of distribution, claiming the single distribution slot, or `wait_for` runs out.
///
/// Every other connection - failing its handshake, sending anything else, or being
/// refused - is closed, logged with its address and the reason, and the listener goes on
/// waiting; such refusals are not launch failures, so `launched` is told nothing of them,
/// only the `--wait` timeout is. Handshakes and first messages run concurrently, each
/// pending connection under a short timeout, so a slow or silent client never holds the
/// listener.
async fn listen_loop(
    listener: TcpListener,
    acceptor: Option<TlsAcceptor>,
    encrypted: bool,
    version: Version,
    expect_key: Uuid,
    emit_key: Uuid,
    loader: Loader,
    secret_sources: Vec<(String, Arc<dyn SecretSource>)>,
    wait_for: Option<Duration>,
    max_duration: Option<Duration>,
    logs_senders: Vec<Sender<Log>>,
    debug_senders: Vec<Sender<Event>>,
    debug_level: Option<DebugLevel>,
    program_dump_sender: Option<Sender<ProgramDump>>,
    launched: Option<LaunchedCallback>,
    ended: Option<EndedCallback>,
) -> bool {
    // The address actually bound, so a port chosen by the system (port 0) is told too.
    let local_addr = listener
        .local_addr()
        .map(|addr| addr.to_string())
        .unwrap_or_else(|_| "unknown address".to_string());
    log(
        &logs_senders,
        Level::Info,
        format!(
            "Listening on {local_addr} {}, waiting {} for a distant engine to ask for distribution",
            if encrypted { "with TLS" } else { "without TLS" },
            match wait_for {
                Some(wait_for) => format!("up to {wait_for:?}"),
                None => "without time limit".to_string(),
            }
        ),
    )
    .await;

    let deadline = wait_for.map(|wait_for| std::time::Instant::now() + wait_for);
    let claimed = Arc::new(AtomicBool::new(false));
    let launch = AsyncMutex::new(Some(Launch {
        loader,
        secret_sources,
        max_duration,
        debug_senders,
        debug_level,
        program_dump_sender,
        launched,
        ended,
    }));

    // Handshakes and first messages of the pending connections, polled concurrently
    // by this loop: one slow or silent client never holds the listener.
    let mut greetings: FuturesUnordered<Pin<Box<dyn Future<Output = Greeted>>>> =
        FuturesUnordered::new();

    loop {
        enum Event {
            Accepted(std::io::Result<(smol::net::TcpStream, SocketAddr)>),
            Deadline,
            Greeted(Greeted),
        }

        let event = if greetings.is_empty() {
            match accept_or_deadline(&listener, deadline).await {
                Some(accepted) => Event::Accepted(accepted),
                None => Event::Deadline,
            }
        } else {
            smol::future::or(
                async {
                    match accept_or_deadline(&listener, deadline).await {
                        Some(accepted) => Event::Accepted(accepted),
                        None => Event::Deadline,
                    }
                },
                async { Event::Greeted(greetings.next().await.expect("greetings not empty")) },
            )
            .await
        };

        match event {
            Event::Accepted(Ok((stream, addr))) => {
                let greeting = Greeting {
                    acceptor: acceptor.clone(),
                    version: version.clone(),
                    expect_key,
                    emit_key,
                    logs_senders: logs_senders.clone(),
                    claimed: Arc::clone(&claimed),
                };
                greetings.push(Box::pin(greeting.greet(stream, addr)));
            }
            Event::Accepted(Err(err)) => {
                refused(
                    &logs_senders,
                    None,
                    format!("Cannot accept connection: {err}"),
                )
                .await;
            }
            Event::Greeted(Greeted::Claimed(protocol)) => {
                // A valid engine took the distribution: run it, however long it lasts.
                // Still-pending greetings are dropped, their connections closed with them.
                if let Some(launch) = launch.lock().await.take() {
                    return launch_listen_stream(protocol, encrypted, launch, &logs_senders).await;
                } else {
                    return false;
                }
            }
            Event::Greeted(Greeted::Refused) => {}
            Event::Deadline => {
                // Connections still being greeted keep their handshake timeout to
                // complete their ask of distribution; one claiming the distribution
                // has its run started and waited in full, none gives the timeout back.
                let claimed_in_time = if greetings.is_empty() {
                    None
                } else {
                    smol::future::or(
                        async {
                            while let Some(greeted) = greetings.next().await {
                                if let Greeted::Claimed(protocol) = greeted {
                                    return Some(protocol);
                                }
                            }
                            None
                        },
                        async {
                            smol::Timer::after(handshake_timeout()).await;
                            None
                        },
                    )
                    .await
                };
                if let Some(protocol) = claimed_in_time {
                    if let Some(launch) = launch.lock().await.take() {
                        return launch_listen_stream(protocol, encrypted, launch, &logs_senders)
                            .await;
                    } else {
                        return false;
                    }
                }
                log(
                    &logs_senders,
                    Level::Error,
                    format!(
                        "No distant engine asked for distribution within {:?}",
                        wait_for.unwrap_or_default()
                    ),
                )
                .await;
                if let Some(launch) = launch.lock().await.take() {
                    if let Some(launched) = launch.launched {
                        launched(Err("Distribution timeout".to_string())).await;
                    }
                }
                return false;
            }
        }
    }
}

/// Gives the next accepted connection, or `None` once `deadline` passed.
async fn accept_or_deadline(
    listener: &TcpListener,
    deadline: Option<std::time::Instant>,
) -> Option<std::io::Result<(smol::net::TcpStream, SocketAddr)>> {
    match deadline {
        Some(deadline) => {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                None
            } else {
                timeout(remaining, listener.accept()).await.ok()
            }
        }
        None => Some(listener.accept().await),
    }
}

/// The stream of a distribution connection, TLS-encrypted or not.
type Connection = Either<TlsStream<smol::net::TcpStream>, smol::net::TcpStream>;

/// Outcome of the greeting of one accepted connection.
enum Greeted {
    /// The connection was refused, logged, and closed; the listener goes on waiting.
    Refused,
    /// The connection was answered `accept` and claimed the single distribution slot.
    Claimed(Arc<Protocol<Connection>>),
}

/// Greets one accepted connection: TLS handshake, first message, and answer to it.
/// A connection refused here is logged and closed, the listener never knowing of it;
/// a valid one is answered `accept` and claims the single distribution slot.
struct Greeting {
    acceptor: Option<TlsAcceptor>,
    version: Version,
    expect_key: Uuid,
    emit_key: Uuid,
    logs_senders: Vec<Sender<Log>>,
    claimed: Arc<AtomicBool>,
}

impl Greeting {
    async fn greet(self, stream: smol::net::TcpStream, addr: SocketAddr) -> Greeted {
        let Self {
            acceptor,
            version,
            expect_key,
            emit_key,
            logs_senders,
            claimed,
        } = self;

        let stream = if let Some(acceptor) = acceptor {
            match timeout(handshake_timeout(), acceptor.accept(stream)).await {
                Ok(Ok(stream)) => Either::Left(stream),
                Ok(Err(err)) => {
                    refused(
                        &logs_senders,
                        Some(addr),
                        format!("TLS handshake failed: {err}"),
                    )
                    .await;
                    return Greeted::Refused;
                }
                Err(()) => {
                    refused(
                        &logs_senders,
                        Some(addr),
                        format!("TLS handshake not completed in {:?}", handshake_timeout()),
                    )
                    .await;
                    return Greeted::Refused;
                }
            }
        } else {
            Either::Right(stream)
        };

        let protocol = Arc::new(Protocol::new(stream));

        let ask = match timeout(handshake_timeout(), protocol.recv_message()).await {
            Ok(Ok(Message::AskDistribution(ask))) => ask,
            Ok(Ok(message)) => {
                refused(
                    &logs_senders,
                    Some(addr),
                    format!("Message other than an ask of distribution received: {message:?}"),
                )
                .await;
                return Greeted::Refused;
            }
            Ok(Err(err)) => {
                refused(
                    &logs_senders,
                    Some(addr),
                    format!("Cannot read the ask of distribution: {err}"),
                )
                .await;
                return Greeted::Refused;
            }
            Err(()) => {
                refused(
                    &logs_senders,
                    Some(addr),
                    format!(
                        "Ask of distribution not received in {:?}",
                        handshake_timeout()
                    ),
                )
                .await;
                return Greeted::Refused;
            }
        };

        let (accept, reason) = if &ask.melodium_version == &version
            && ask.distribution_version == VERSION
            && ask.key == expect_key
            && &ask.group_id == execution_group_id()
        {
            (true, None)
        } else if ask.key != expect_key {
            (false, Some("the key is not the expected one".to_string()))
        } else if &ask.melodium_version != &version {
            (
                false,
                Some(format!(
                    "its Mélodium version {} differs from {version}",
                    ask.melodium_version
                )),
            )
        } else if ask.distribution_version != VERSION {
            (
                false,
                Some(format!(
                    "its distribution version {} differs from {}",
                    ask.distribution_version, VERSION
                )),
            )
        } else {
            (
                false,
                Some(format!(
                    "its group {} differs from {}",
                    ask.group_id,
                    execution_group_id()
                )),
            )
        };

        // A connection arriving while another one already claimed the distribution is
        // refused before anything is answered to it.
        if accept && claimed.load(Ordering::SeqCst) {
            refused(
                &logs_senders,
                Some(addr),
                "a distribution was already taken by another connection".to_string(),
            )
            .await;
            return Greeted::Refused;
        }

        let confirmation = Message::ConfirmDistribution(ConfirmDistribution {
            melodium_version: version.clone(),
            distribution_version: VERSION.clone(),
            key: emit_key,
            accept,
            confirming_run_id: *melodium_engine::execution_run_id(),
            group_id: *melodium_engine::execution_group_id(),
        });

        if !accept {
            // The refusal is answered, the attempt logged, and the listener goes on
            // waiting: this is not a launch failure, `launched` is told nothing of it.
            let _ = protocol.send_message(confirmation).await;
            refused(&logs_senders, Some(addr), reason.unwrap()).await;
            return Greeted::Refused;
        }

        if protocol.send_message(confirmation).await.is_err() {
            refused(
                &logs_senders,
                Some(addr),
                "the connection closed before the distribution was confirmed".to_string(),
            )
            .await;
            return Greeted::Refused;
        }

        // This connection claims the single distribution slot.
        if claimed.swap(true, Ordering::SeqCst) {
            refused(
                &logs_senders,
                Some(addr),
                "a distribution was already taken by another connection".to_string(),
            )
            .await;
            return Greeted::Refused;
        }

        log(
            &logs_senders,
            Level::Info,
            format!(
                "Connection from {addr} accepted, distribution taken by run {}",
                ask.asking_run_id
            ),
        )
        .await;

        Greeted::Claimed(protocol)
    }
}

/// Logs a refused connection attempt, with its address and the reason, to the logs of
/// the worker. Refusals are not launch failures: they are not reported as such to the
/// API, only the `--wait` timeout is.
async fn refused(logs_senders: &[Sender<Log>], addr: Option<SocketAddr>, reason: String) {
    let message = match addr {
        Some(addr) => format!("Connection from {addr} refused: {reason}"),
        None => format!("Connection refused: {reason}"),
    };
    log(logs_senders, Level::Warning, message).await;
}

/// Logs that the listener could not start, and tells `launched` the launch failed.
/// Always gives `false`, as no distribution was launched.
async fn not_listening(
    logs_senders: &[Sender<Log>],
    launched: Option<LaunchedCallback>,
    message: String,
) -> bool {
    log(logs_senders, Level::Error, message.clone()).await;
    if let Some(launched) = launched {
        launched(Err(message)).await;
    }
    false
}

/// Logs `message` from the listener, labelled `distribution`, to the logs of the worker.
async fn log(logs_senders: &[Sender<Log>], level: Level, message: String) {
    let log = Log {
        timestamp: chrono::Utc::now(),
        level,
        label: "distribution".to_string(),
        message,
        track_id: None,
        run_id: Some(*melodium_engine::execution_run_id()),
        group_id: Some(*melodium_engine::execution_group_id()),
    };
    for sender in logs_senders {
        let _ = sender.send(log.clone()).await;
    }
}

/// Returns `true` if the run actually launched and went through its lifecycle; `false` if
/// launch never happened. `ended`, if given, is called once that lifecycle is genuinely over,
/// before this function returns.
pub async fn launch_listen_localcert(
    bind: SocketAddr,
    version: &Version,
    expect_key: Uuid,
    emit_key: Uuid,
    loader: Loader,
    secret_sources: Vec<(String, Arc<dyn SecretSource>)>,
    wait_for: Option<Duration>,
    max_duration: Option<Duration>,
    logs_senders: Vec<Sender<Log>>,
    debug_senders: Vec<Sender<Event>>,
    debug_level: Option<DebugLevel>,
    program_dump_sender: Option<Sender<ProgramDump>>,
    launched: Option<LaunchedCallback>,
    ended: Option<EndedCallback>,
) -> bool {
    launch_listen(
        bind,
        CERTIFICATE_CHAIN,
        LOCALHOST_KEY,
        version,
        expect_key,
        emit_key,
        loader,
        secret_sources,
        wait_for,
        max_duration,
        logs_senders,
        debug_senders,
        debug_level,
        program_dump_sender,
        launched,
        ended,
    )
    .await
}

/// Returns `true` if the run actually launched and went through its lifecycle; `false` if
/// launch never happened. `ended`, if given, is called once that lifecycle is genuinely over,
/// before this function returns.
pub async fn launch_listen_unsecure(
    bind: SocketAddr,
    version: &Version,
    expect_key: Uuid,
    emit_key: Uuid,
    loader: Loader,
    secret_sources: Vec<(String, Arc<dyn SecretSource>)>,
    wait_for: Option<Duration>,
    max_duration: Option<Duration>,
    logs_senders: Vec<Sender<Log>>,
    debug_senders: Vec<Sender<Event>>,
    debug_level: Option<DebugLevel>,
    program_dump_sender: Option<Sender<ProgramDump>>,
    launched: Option<LaunchedCallback>,
    ended: Option<EndedCallback>,
) -> bool {
    let listener = match TcpListener::bind(bind).await {
        Ok(listener) => listener,
        Err(err) => {
            return not_listening(
                &logs_senders,
                launched,
                format!("Cannot listen on {bind}: {err}"),
            )
            .await;
        }
    };

    listen_loop(
        listener,
        None,
        false,
        version.clone(),
        expect_key,
        emit_key,
        loader,
        secret_sources,
        wait_for,
        max_duration,
        logs_senders,
        debug_senders,
        debug_level,
        program_dump_sender,
        launched,
        ended,
    )
    .await
}

/// Runs the distribution on a connection whose ask of distribution was validated and
/// answered with `accept`, launching it with the taken `launch` context.
///
/// Returns `true` if the run actually launched and went through its lifecycle; `false` if
/// launch never happened. `ended`, if given, is called once that lifecycle is genuinely
/// over (protocol/engine teardown complete), before this function returns.
async fn launch_listen_stream<S: Read + Write + Unpin + Send + 'static>(
    protocol: Arc<Protocol<S>>,
    encrypted: bool,
    launch: Launch,
    logs_senders: &[Sender<Log>],
) -> bool {
    let Launch {
        loader,
        secret_sources,
        max_duration,
        debug_senders,
        debug_level,
        program_dump_sender,
        launched,
        ended,
    } = launch;

    let (distributed_collection, entrypoint, parameters) = match protocol.recv_message().await {
        Ok(Message::LoadAndLaunch(lal)) => {
            if let Some(program_dump_sender) = program_dump_sender {
                let _ = program_dump_sender
                    .send(ProgramDump {
                        collection: lal.collection.clone(),
                        entrypoint: lal.entrypoint.clone(),
                        parameters: lal
                            .parameters
                            .iter()
                            .map(|(name, value)| (name.clone(), value.without_secret_values()))
                            .collect(),
                    })
                    .await;
                program_dump_sender.close();
            }
            (lal.collection, lal.entrypoint, lal.parameters)
        }
        _ => {
            let message = "No load provided".to_string();
            log(logs_senders, Level::Error, message.clone()).await;
            if let Some(launched) = launched {
                launched(Err(message)).await;
            }
            return false;
        }
    };

    // Proceed to load of compiled elements
    let mut result = DistributionResult::new_success(());
    for element in distributed_collection.elements() {
        if element.is_compiled() {
            if let Ok(identifier) = TryInto::<Identifier>::try_into(element.identifier()) {
                let _: Option<Identifier> = result.merge_degrade_failure(DistributionResult::from(
                    loader.load(&identifier.into()),
                ));
            } else {
                result = result.and_degrade_failure(DistributionResult::from::<(), _, _>(
                    SharingResult::new_failure(SharingError::invalid_identifier(
                        18,
                        element.identifier().clone(),
                    )),
                ));
            }
        }
    }

    if let Err(fail) = result.as_result() {
        log(
            logs_senders,
            Level::Error,
            format!("Cannot load the distributed program: {fail}"),
        )
        .await;
        protocol
            .send_message(Message::LaunchStatus(messages::LaunchStatus::Failure(
                fail.to_string(),
            )))
            .await
            .unwrap();
    }

    let mut collection = loader.collection().clone();

    // Proceed descriptor build
    for element in distributed_collection.elements() {
        if !element.is_compiled() {
            match element {
                melodium_share::Element::Model(m) => {
                    let model: Option<Arc<Model>> = result.merge_degrade_failure(
                        DistributionResult::from(m.make_descriptor(&collection)),
                    );
                    if let Some(model) = model {
                        collection.insert(Entry::Model(Arc::clone(&model) as Arc<dyn CommonModel>));
                    }
                }
                melodium_share::Element::Treatment(t) => {
                    let treatment: Option<Arc<Treatment>> = result.merge_degrade_failure(
                        DistributionResult::from(t.make_descriptor(&collection)),
                    );
                    if let Some(treatment) = treatment {
                        collection.insert(Entry::Treatment(
                            Arc::clone(&treatment) as Arc<dyn CommonTreatment>
                        ));
                    }
                }
                _ => {}
            }
        }
    }

    let collection = Arc::new(collection);

    // Proceed to design
    for element in distributed_collection.elements() {
        if !element.is_compiled() {
            match element {
                melodium_share::Element::Model(m) => {
                    result = result
                        .and_degrade_failure(DistributionResult::from(m.make_design(&collection)));
                }
                melodium_share::Element::Treatment(t) => {
                    result = result
                        .and_degrade_failure(DistributionResult::from(t.make_design(&collection)));
                }
                _ => {}
            }
        }
    }

    // Give it to engine, secrets keeping the policy they were sent with
    let mut values = HashMap::with_capacity(parameters.len());
    for (name, value) in parameters {
        match value.from_wire(&collection) {
            Some(value) => {
                values.insert(name, value);
            }
            None => {
                let message = format!("Parameter '{name}' could not be received");
                log(logs_senders, Level::Error, message.clone()).await;
                let _ = protocol
                    .send_message(Message::LaunchStatus(messages::LaunchStatus::Failure(
                        message.clone(),
                    )))
                    .await;
                if let Some(launched) = launched {
                    launched(Err(message)).await;
                }
                return false;
            }
        }
    }
    let entrypoint: Identifier = entrypoint.try_into().unwrap();
    // See the matching comment in melodium/src/lib.rs::launch: `DebugLevel::Detailed`
    // clones every transmitted payload into debug events, which is unsafe for
    // byte-heavy streams. This side already bounds its debug channel
    // (`debug_channel_capacity`), so it degrades to backpressure rather than unbounded
    // growth, but there is no reason to pay the cloning cost at all when nothing
    // downstream asked for debug events - unless the caller explicitly picked a level.
    let debug_level = debug_level.unwrap_or_else(|| {
        if debug_senders.is_empty() {
            DebugLevel::None
        } else {
            DebugLevel::Basic
        }
    });
    let engine = melodium_engine::new_engine(Arc::clone(&collection), Level::Trace, debug_level);
    engine.set_auto_end(false);
    for (scheme, source) in secret_sources {
        // Given before genesis, so never refused.
        let _ = engine.add_secret_source(&scheme, source);
    }

    let (logs_sender, logs_receiver) = bounded(log_channel_capacity());
    engine.add_logs_listener(logs_sender);
    for log_sender in logs_senders {
        engine.add_logs_listener(log_sender.clone());
    }
    let watchdog_logs_receiver = logs_receiver.clone();

    let (debug_sender, debug_receiver) = bounded(debug_channel_capacity());
    engine.add_debug_listener(debug_sender);
    for debug_sender in debug_senders {
        engine.add_debug_listener(debug_sender);
    }
    let watchdog_debug_receiver = debug_receiver.clone();

    if let Err(fail) = engine.genesis(&entrypoint, values).as_result() {
        log(
            logs_senders,
            Level::Error,
            format!("Cannot launch {entrypoint}: {fail}"),
        )
        .await;
        protocol
            .send_message(Message::LaunchStatus(messages::LaunchStatus::Failure(
                fail.to_string(),
            )))
            .await
            .unwrap();
        if let Some(launched) = launched {
            launched(Err(fail.to_string())).await;
        }
        return false;
    }

    protocol
        .send_message(Message::LaunchStatus(messages::LaunchStatus::Ok))
        .await
        .unwrap();

    log(
        logs_senders,
        Level::Info,
        format!("Distribution launched, running {entrypoint}"),
    )
    .await;

    if let Some(launched) = launched {
        launched(Ok(())).await;
    }

    let barrier = Arc::new(Barrier::new(2));
    let expired = Arc::new(AtomicBool::new(false));
    let limit = {
        let engine = Arc::clone(&engine);
        let barrier = Arc::clone(&barrier);
        let expired = Arc::clone(&expired);
        async move {
            if let Some(max_duration) = max_duration {
                futures::future::select_all([
                    async {
                        barrier.wait().await;
                    }
                    .boxed(),
                    async {
                        smol::Timer::after(max_duration).await;
                        expired.store(true, core::sync::atomic::Ordering::Relaxed);
                    }
                    .boxed(),
                ])
                .await;
                engine.end().await;
            } else {
                barrier.wait().await;
            }
        }
    };
    let live = {
        let engine = Arc::clone(&engine);
        let protocol = Arc::clone(&protocol);
        async move {
            live_until_interrupted(&engine, INTERRUPTION_GRACE).await;
            let _ = protocol.send_message(Message::Ended).await;
            if !expired.load(core::sync::atomic::Ordering::Relaxed) {
                barrier.wait().await;
            }
        }
    };
    let run = async {
        let engine = Arc::clone(&engine);
        let protocol = Arc::clone(&protocol);
        let collection = Arc::clone(&collection);

        let tracks_entry_outputs = Arc::new(AsyncRwLock::new(HashMap::new()));
        let tracks_entry_inputs = Arc::new(AsyncRwLock::new(HashMap::new()));

        // Secrets sent back follow their transmission policy, on behalf of the entrypoint.
        let secrets_access = engine.secrets_access(entrypoint.clone(), None, None);

        let manage_message = {
            let protocol = Arc::clone(&protocol);
            let secrets_access = secrets_access.clone();
            let engine = Arc::clone(&engine);
            let collection = Arc::clone(&collection);
            let tracks_entry_outputs = Arc::clone(&tracks_entry_outputs);
            move |message| {
                let protocol = Arc::clone(&protocol);
                let secrets_access = secrets_access.clone();
                let engine = Arc::clone(&engine);
                let collection = Arc::clone(&collection);
                let tracks_entry_outputs = Arc::clone(&tracks_entry_outputs);
                let tracks_entry_inputs = Arc::clone(&tracks_entry_inputs);
                async move {
                    match message {
                        Message::Instanciate(instanciate) => {
                            let protocol = Arc::clone(&protocol);
                            let tracks_entry_outputs = Arc::clone(&tracks_entry_outputs);
                            let tracks_entry_inputs = Arc::clone(&tracks_entry_inputs);
                            let track_id = instanciate.id;

                            // Weak, as the engine keeps the futures made by this callback.
                            let weak_engine = Arc::downgrade(&engine);
                            if let Err(failure) = engine
                                .instanciate(Some(Box::new({
                                    let protocol = Arc::clone(&protocol);
                                    move |entry_outputs, entry_inputs| {
                                        let mut inputs_management = Vec::new();
                                        let mut inputs_storage = HashMap::new();
                                        for (name, input) in entry_inputs {
                                            let protocol = Arc::clone(&protocol);
                                            let secrets_access = secrets_access.clone();
                                            let weak_engine = weak_engine.clone();
                                            let input = Arc::new(input);
                                            inputs_storage.insert(name.clone(), Arc::clone(&input));
                                            let listener = async move {
                                                'recv: while let Ok(data) = input.recv_many().await
                                                {
                                                    // Converts the already-packed local
                                                    // batch directly into the wire batch
                                                    // type, instead of exploding it into
                                                    // one `RawValue` per tick first — see
                                                    // `melodium_share::TransmissionValue`.
                                                    let data = match WireTransmissionValue::to_wire(
                                                        data,
                                                        &secrets_access,
                                                        encrypted,
                                                    )
                                                    .await
                                                    {
                                                        Ok(data) => data,
                                                        Err(error) => {
                                                            if let Some(engine) =
                                                                weak_engine.upgrade()
                                                            {
                                                                engine
                                                                    .log(
                                                                        Level::Error,
                                                                        "distribution".to_string(),
                                                                        format!("Cannot send '{name}' back to the engine that asked for the distribution, {error}"),
                                                                    )
                                                                    .await;
                                                            }
                                                            input.close();
                                                            break 'recv;
                                                        }
                                                    };

                                                    // Split before constructing the
                                                    // message, same reasoning as
                                                    // `distrib-mel`'s `send_data`: each
                                                    // chunk is a complete, independent
                                                    // OutputData, and the receiving side
                                                    // already forwards each one on its
                                                    // own (see `Message::OutputData`
                                                    // handling), so no reassembly is
                                                    // needed on receipt.
                                                    for chunk in
                                                        data.chunked(max_batch_chunk_bytes())
                                                    {
                                                        if protocol
                                                            .send_message(Message::OutputData(
                                                                OutputData {
                                                                    id: track_id,
                                                                    name: name.clone(),
                                                                    data: chunk,
                                                                },
                                                            ))
                                                            .await
                                                            .is_err()
                                                        {
                                                            input.close();
                                                            break 'recv;
                                                        }
                                                    }
                                                }
                                                let _ = protocol
                                                    .send_message(Message::CloseOutput(
                                                        CloseOutput {
                                                            id: track_id,
                                                            name: name.clone(),
                                                        },
                                                    ))
                                                    .await;
                                            };
                                            inputs_management.push(Box::new(Box::pin(listener)));
                                        }

                                        let protocol = Arc::clone(&protocol);
                                        vec![Box::new(Box::pin(async move {
                                            {
                                                tracks_entry_inputs
                                                    .write()
                                                    .await
                                                    .insert(track_id, inputs_storage);

                                                tracks_entry_outputs
                                                    .write()
                                                    .await
                                                    .insert(track_id, entry_outputs);
                                            }

                                            let _ = protocol
                                                .send_message(Message::InstanciateStatus(
                                                    InstanciateStatus::Ok { id: track_id },
                                                ))
                                                .await;

                                            futures::future::join_all(inputs_management).await;

                                            ResultStatus::Ok
                                        }))]
                                    }
                                })))
                                .await
                                .as_result()
                            {
                                let _ = protocol
                                    .send_message(Message::InstanciateStatus(
                                        InstanciateStatus::Failure {
                                            id: track_id,
                                            message: failure.to_string(),
                                        },
                                    ))
                                    .await;
                            }
                        }
                        Message::InputData(input_data) => {
                            if let Some(outputs) =
                                tracks_entry_outputs.read().await.get(&input_data.id)
                            {
                                if let Some(output) = outputs.get(&input_data.name) {
                                    // Converts the wire batch directly back to the local
                                    // packed representation, preserving whatever shape it
                                    // arrived in (scalar batch, packed-array batch, or
                                    // mixed `Other`) instead of boxing everything through
                                    // `TransmissionValue::Other`.
                                    let data =
                                        match input_data.data.to_transmission_value(&collection) {
                                            Some(data) => data,
                                            None => {
                                                let _ = protocol
                                                    .send_message(Message::CloseInput(CloseInput {
                                                        id: input_data.id,
                                                        name: input_data.name.clone(),
                                                    }))
                                                    .await;
                                                return;
                                            }
                                        };
                                    match output.send_many(data).await {
                                        Ok(_) => {}
                                        Err(_) => {
                                            let _ = protocol
                                                .send_message(Message::CloseInput(CloseInput {
                                                    id: input_data.id,
                                                    name: input_data.name.clone(),
                                                }))
                                                .await;
                                        }
                                    }
                                }
                            }
                        }
                        Message::CloseInput(close_input) => {
                            if let Some(outputs) =
                                tracks_entry_outputs.read().await.get(&close_input.id)
                            {
                                if let Some(output) = outputs.get(&close_input.name) {
                                    output.close().await;
                                }
                            }
                        }
                        Message::CloseOutput(close_output) => {
                            if let Some(inputs) =
                                tracks_entry_inputs.read().await.get(&close_output.id)
                            {
                                if let Some(input) = inputs.get(&close_output.name) {
                                    input.close();
                                }
                            }
                        }
                        Message::Ended => {
                            for (_, outputs) in tracks_entry_outputs.read().await.iter() {
                                for (_, output) in outputs {
                                    output.close().await;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        };

        let mut messages_futures = FuturesUnordered::new();

        // `InputData`/`CloseInput` messages for the same (id, name) port are read off the wire
        // in order, but dispatched as independent, concurrently-polled futures below -
        // `FuturesUnordered` makes no completion-order guarantee between them. `InputData`
        // writes into the entry's local engine `Output`, which (per its byte-size watermark) can
        // genuinely suspend when the local consumer is behind; if a same-port `CloseInput` -
        // whose own `.close()` call has comparatively little to await - gets polled first, it
        // closes that `Output` out from under a still-pending write, silently dropping the
        // tail of the data (see the client-side twin of this fix in `distrib-mel` for the full
        // story - this is the same race, mirrored). This map chains same-key messages so each
        // one explicitly awaits the previous one for that key before doing its own work,
        // restoring wire order without serializing unrelated ports against each other.
        let mut port_chains = HashMap::new();

        let unfold_protocol = unfold(true, |still_valid| {
            let protocol = Arc::clone(&protocol);
            async move {
                if still_valid {
                    match protocol.recv_message().await {
                        Ok(Message::Ended) => Some((Ok(Message::Ended), false)),
                        Err(err) => Some((Err(err), false)),
                        Ok(msg) => Some((Ok(msg), true)),
                    }
                } else {
                    None
                }
            }
        })
        .fuse();

        pin_mut!(unfold_protocol);

        loop {
            if messages_futures.len() < max_concurrent_messages() {
                select! {
                    message = unfold_protocol.select_next_some() => {

                        match message {
                            Ok(Message::Ended) => {
                                break;
                            }
                            Err(_err) => {
                                break;
                            }
                            Ok(msg) => {
                                let key = match &msg {
                                    Message::InputData(id) => Some((id.id, id.name.clone())),
                                    Message::CloseInput(ci) => Some((ci.id, ci.name.clone())),
                                    _ => None,
                                };
                                let prev =
                                    key.as_ref().and_then(|k| port_chains.get(k).cloned());
                                let fut = manage_message(msg);
                                let chained = async move {
                                    if let Some(prev) = prev {
                                        prev.await;
                                    }
                                    fut.await;
                                }
                                .boxed()
                                .shared();
                                if let Some(key) = key {
                                    port_chains.insert(key, chained.clone());
                                }
                                messages_futures.push(chained);
                            }
                        }
                    }
                    () = messages_futures.select_next_some() => {}
                    complete => break,
                }
            } else {
                // At the concurrency cap: stop pulling new messages off the socket until a
                // handler finishes, so a locally slow consumer throttles this connection's read
                // side instead of letting decoded message payloads pile up in memory. `next()`
                // only returns `None` on an empty stream, which cannot happen here since the
                // `if` above guarantees at least one in-flight future.
                if messages_futures.next().await.is_none() {
                    break;
                }
            }
        }

        for (_, outputs) in tracks_entry_outputs.read().await.iter() {
            for (_, output) in outputs {
                output.close().await;
            }
        }
        engine.end().await;
    };
    let logs = {
        let protocol = Arc::clone(&protocol);

        async move {
            while let Ok(log) = logs_receiver.recv().await {
                if protocol.send_message(Message::Log(log)).await.is_err() {
                    break;
                }
            }
            let _ = protocol.send_message(Message::LogEnded).await;
        }
    };
    let debug = {
        let protocol = Arc::clone(&protocol);

        async move {
            while let Ok(event) = debug_receiver.recv().await {
                if protocol
                    .send_message(Message::Debug(
                        serde_json::to_string(&melodium_share::Event::from(&event))
                            .unwrap_or_else(|_| "\"<failed to serialize debug event>\"".to_string())
                            .into(),
                    ))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            let _ = protocol.send_message(Message::DebugEnded).await;
        }
    };
    let probe = {
        let engine = Arc::clone(&engine);
        let protocol = Arc::clone(&protocol);
        async move {
            loop {
                smol::Timer::after(Duration::from_secs(10)).await;
                // A single failed probe send doesn't prove the connection is dead: it can
                // just as well be a transient hiccup over a real network (TLS
                // renegotiation, a brief stall, ordinary internet jitter) on an otherwise
                // healthy connection. Forcibly ending the engine's own still-running work
                // over that alone would cut a genuinely in-progress job short. Give the
                // connection a few more chances before actually giving up on it.
                let mut attempts = 0;
                let mut succeeded = false;
                while attempts < PROBE_RETRY_ATTEMPTS {
                    if protocol.send_message(Message::Probe).await.is_ok() {
                        succeeded = true;
                        break;
                    }
                    attempts += 1;
                    if attempts < PROBE_RETRY_ATTEMPTS {
                        smol::Timer::after(PROBE_RETRY_DELAY).await;
                    }
                }
                if !succeeded {
                    engine.end().await;
                    break;
                }
            }
            protocol.close().await;
        }
    };

    let probe = smol::spawn(probe);

    // `logs`/`debug` are spawned as independent tasks, not joined alongside
    // `limit`/`live`/`run` below: they must be actively polled and forwarding to the
    // peer for the whole duration of the run, not just after the real work is done -
    // otherwise log/debug events only get sent once the job already finished, instead
    // of arriving live while it's in progress.
    let logs = smol::spawn(logs);
    let debug = smol::spawn(debug);

    // `limit`/`live`/`run` complete once real work is genuinely done: `max_duration`
    // elapsing, the engine reporting itself ended, or the peer confirming `Ended` /
    // the protocol erroring out (including via the probe retry loop above giving up).
    // None of them are time-bounded by anything shorter than the run's own
    // `max_duration`, so joining them here can legitimately take as long as the
    // distributed work does - a job that runs for hours must not have its connection
    // torn out from under it by an unrelated fixed timer.
    futures::join!(limit, live, run);

    // Only past this point do we bound how long we wait for `logs`/`debug` to finish
    // flushing whatever's left: `engine.end()` has already run (via `limit`/`live`/`run`
    // above), which closes the listeners those two tasks are reading from, so they
    // should wrap up quickly on their own. If the peer never confirms and the
    // connection stays silently open, they could otherwise hang forever - so only this
    // remaining, genuinely-bounded tail is raced against the watchdog, instead of the
    // watchdog racing the actual distributed work from the start.
    if timeout(teardown_timeout(), async {
        futures::join!(logs, debug);
    })
    .await
    .is_err()
    {
        engine.end().await;
        protocol.close().await;
        watchdog_logs_receiver.close();
        watchdog_debug_receiver.close();
    }

    protocol.close().await;
    probe.cancel().await;

    if let Some(ended) = ended {
        ended().await;
    }

    true
}

fn acceptor(
    mut certificate_chain: &[u8],
    mut key: &[u8],
) -> Result<TlsAcceptor, Box<dyn std::error::Error>> {
    let certs = rustls_pemfile::certs(&mut certificate_chain)
        .filter_map(|res| res.ok())
        .collect();
    let key = rustls_pemfile::pkcs8_private_keys(&mut key)
        .next()
        .ok_or("no PKCS8 private key found")??;

    Ok(TlsAcceptor::from(Arc::new(
        futures_rustls::rustls::ServerConfig::builder_with_protocol_versions(&[
            &futures_rustls::rustls::version::TLS13,
        ])
        .with_no_client_auth()
        .with_single_cert(certs, futures_rustls::pki_types::PrivateKeyDer::Pkcs8(key))?,
    )))
}
