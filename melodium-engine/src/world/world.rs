use super::masking::Masking;
#[cfg(feature = "environment")]
use super::secret_sources::EnvironmentSource;
#[cfg(feature = "filesystem")]
use super::secret_sources::FileSource;
use super::{ExecutionTrack, InfoTrack, SourceEntry, TrackResult};
use crate::building::{
    model::get_builder as get_builder_model, treatment::get_builder as get_builder_treatment,
    BuildId, Builder, CheckEnvironment, CheckState,
    /*CheckEnvironment,*/ ContextualEnvironment, FeedingInputs, GenesisEnvironment,
    StaticBuildResult,
};
use crate::building::{CheckStep, HostTreatment};
use crate::debug::{
    DebugLevel, Event, EventKind, TrackCreation, TransmissionDebug, TransmissionDetails,
};
use crate::engine::Engine;
use crate::error::{LogicError, LogicErrors, LogicResult};
use crate::transmission::{Input, Output, Outputs};
use async_channel::{unbounded, Receiver, Sender};
use async_lock::{Barrier, Mutex, RwLock as AsyncRwLock};
use async_trait::async_trait;
use chrono::Utc;
use core::fmt::Debug;
use core::sync::atomic::AtomicUsize;
use futures::future::{abortable, AbortHandle, Aborted};
use futures::join;
use futures::stream::{FuturesUnordered, StreamExt};
use futures::{pin_mut, select, FutureExt};
use melodium_common::descriptor::{
    Collection, DataType, Entry as CollectionEntry, Flow, Identifier, Treatment,
};
use melodium_common::executive::{
    check_secret_resolution, register_wipe, Context as ExecutiveContext, ContinuousFuture,
    DirectCreationCallback, DistantEvent, Input as ExecutiveInput, Level as LogLevel, Log, Model,
    ModelId, Output as ExecutiveOutput, ResultStatus, RevealedValues, Secret, SecretAudit,
    SecretAuditOutcome, SecretError, SecretId, SecretSource, SecretTransmission, SecretsAccess,
    SecretsHost, TrackCreationCallback, TrackFuture, TrackId, Value, Wipe, World as ExecutiveWorld,
};
use std::collections::{hash_map::Entry, HashMap};
use std::future::Future;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex as SyncMutex, RwLock, Weak,
};
use uuid::Uuid;

/// Track or continuous task running on the thread pool, cancelled when dropped.
#[cfg(not(target_os = "unknown"))]
type Running<T> = async_executor::Task<T>;
/// Track or continuous task, polled in place, as WebAssembly has no threads.
#[cfg(target_os = "unknown")]
type Running<T> = core::pin::Pin<Box<dyn Future<Output = T> + Send>>;

/// Runs `future` on the thread pool, or in place in WebAssembly.
fn run<T: Send + 'static>(future: impl Future<Output = T> + Send + 'static) -> Running<T> {
    #[cfg(not(target_os = "unknown"))]
    {
        crate::runtime::spawn(future)
    }
    #[cfg(target_os = "unknown")]
    {
        Box::pin(future)
    }
}

pub struct World {
    collection: Arc<Collection>,
    auto_reference: Weak<Self>,

    models: RwLock<Vec<Arc<dyn Model>>>,
    sources: RwLock<HashMap<ModelId, HashMap<String, Vec<SourceEntry>>>>,
    secret_sources: RwLock<HashMap<String, Arc<dyn SecretSource>>>,
    /// Sources given before genesis, registered before the ones of models.
    given_secret_sources: RwLock<Vec<(String, Arc<dyn SecretSource>)>>,
    masking: Arc<Masking>,
    /// Whether models can register secret sources, only while genesis asks them to.
    secret_sources_registration: AtomicBool,
    /// Schemes for which a source was registered more than once.
    duplicate_secret_sources: RwLock<Vec<String>>,
    /// Secrets known when the program is built, checked before any model is initialized.
    launch_secrets: RwLock<HashMap<SecretId, Secret>>,
    /// Whether elements can reveal secrets, once every model is initialized.
    secrets_revealing: AtomicBool,

    builders: RwLock<HashMap<Identifier, Arc<dyn Builder>>>,

    errors: RwLock<LogicErrors>,
    main: RwLock<Option<Arc<dyn Treatment>>>,
    main_id: RwLock<Option<Identifier>>,
    main_build_id: RwLock<BuildId>,
    main_gen_env: RwLock<Option<GenesisEnvironment>>,
    main_tracks: RwLock<HashMap<TrackId, FeedingInputs>>,

    continuous_tasks_sender: Sender<ContinuousFuture>,
    continuous_tasks_receiver: Receiver<ContinuousFuture>,

    tracks_counter: Mutex<TrackId>,
    tracks_info: Mutex<HashMap<TrackId, InfoTrack>>,
    /// Contexts of the running tracks having some, given to the tracks inheriting them.
    tracks_contexts: std::sync::Mutex<HashMap<TrackId, Vec<Arc<dyn ExecutiveContext>>>>,
    tracks_sender: Sender<ExecutionTrack>,
    tracks_receiver: Receiver<ExecutionTrack>,
    tracks_running: AtomicUsize,
    /// Tracks whose identifier is given, not sent to run yet.
    tracks_creating: AtomicUsize,

    logs_level: LogLevel,
    logs_sender: Sender<Log>,
    logs_receiver: Receiver<Log>,
    logs_listeners: AsyncRwLock<Vec<Sender<Log>>>,

    debug_level: DebugLevel,
    debug_sender: Sender<Event>,
    debug_receiver: Receiver<Event>,
    debug_listeners: AsyncRwLock<Vec<Sender<Event>>>,

    close_at_continuous_end: AtomicBool,
    continous_ended: AtomicBool,
    continous_ended_barrier: Barrier,
    closing: AtomicBool,

    // Closed once no track is running nor pending, and every continuous task
    // ended or waits for it, independently of `continous_ended`/`auto_end`.
    // Lets a continuous task (which may itself be the only reason
    // `continous_ended` never becomes true, e.g. one waiting on an event only
    // fired once, in reaction to some track having run) find out that no track
    // will ever run again, without relying on an arbitrary timeout.
    no_more_tracks_sender: Sender<()>,
    no_more_tracks_receiver: Receiver<()>,
    no_more_tracks_signaled: AtomicBool,
    has_run_any_track: AtomicBool,
    /// Continuous tasks given and not ended: as they create tracks, no more tracks can
    /// only be told once each ended or waits for it too.
    continuous_alive: AtomicUsize,
    /// Continuous tasks waiting for no more tracks.
    continuous_waiting_tracks: AtomicUsize,
    /// Asks the tracks loop to check again for closing, which is only done there so that
    /// the tracks it counts cannot change during the check.
    closing_check_sender: Sender<()>,
    closing_check_receiver: Receiver<()>,

    /// Whether the engine is stopping its tracks and continuous tasks, see `Engine::stop`.
    stopping: AtomicBool,
    /// Aborts the tracks still running.
    tracks_aborts: SyncMutex<HashMap<TrackId, AbortHandle>>,
    /// Aborts the continuous tasks.
    continuous_aborts: SyncMutex<Vec<AbortHandle>>,
}

impl Debug for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("World")
            .field("models", &self.models.read().unwrap().len())
            .field("sources", &self.sources.read().unwrap().len())
            .field("errors", &self.errors)
            .field("main_build_id", &self.main_build_id)
            .field("continuous_tasks", &self.continuous_tasks_receiver.len())
            .finish()
    }
}

impl World {
    /// Secret sources available in every world: `env:` and `file:`, when Mélodium is built
    /// with the `environment` and `filesystem` features.
    fn builtin_secret_sources() -> HashMap<String, Arc<dyn SecretSource>> {
        #[allow(unused_mut)]
        let mut sources: HashMap<String, Arc<dyn SecretSource>> = HashMap::new();
        #[cfg(feature = "environment")]
        sources.insert("env".to_string(), Arc::new(EnvironmentSource));
        #[cfg(feature = "filesystem")]
        sources.insert("file".to_string(), Arc::new(FileSource));
        sources
    }

    /// The engine side of secrets, never given to elements.
    pub(crate) fn secrets_host(&self) -> Arc<dyn SecretsHost> {
        self.auto_reference.upgrade().unwrap() as Arc<dyn SecretsHost>
    }

    /// Notes the secrets held by `values`, known while the program is built.
    pub(crate) fn add_launch_secrets<'a>(&self, values: impl IntoIterator<Item = &'a Value>) {
        fn find(value: &Value, secrets: &mut HashMap<SecretId, Secret>) {
            match value {
                Value::Secret(secret) => {
                    secrets.insert(secret.id(), secret.clone());
                }
                Value::Vec(values) => values.iter().for_each(|value| find(value, secrets)),
                Value::Option(Some(value)) => find(value, secrets),
                _ => {}
            }
        }

        let mut secrets = self.launch_secrets.write().unwrap();
        values
            .into_iter()
            .for_each(|value| find(value, &mut secrets));
    }

    /// Registers the secret sources given before genesis, then those of every model, then
    /// checks that the secrets known at launch that only this engine can resolve have a
    /// source for their scheme.
    ///
    /// Secrets sent by reference may be resolved by distant engines, with their own
    /// sources, so they are not checked. Derived secrets cannot be sent by reference:
    /// every secret they come from is checked, whatever its transmission.
    fn prepare_secret_sources(&self) -> Vec<LogicError> {
        self.secret_sources_registration
            .store(true, Ordering::Relaxed);
        for (scheme, source) in self.given_secret_sources.write().unwrap().drain(..) {
            // A scheme registered twice makes the launch fail.
            let _ = self.register_secret_source(&scheme, source);
        }
        self.models
            .read()
            .unwrap()
            .iter()
            .for_each(|model| model.register_secret_sources());
        self.secret_sources_registration
            .store(false, Ordering::Relaxed);

        let mut errors: Vec<LogicError> = self
            .duplicate_secret_sources
            .write()
            .unwrap()
            .drain(..)
            .map(|scheme| LogicError::duplicate_secret_source(252, scheme))
            .collect();

        let sources = self.secret_sources.read().unwrap();
        let mut secrets = self
            .launch_secrets
            .write()
            .unwrap()
            .drain()
            .map(|(_, secret)| secret)
            .collect::<Vec<_>>();
        secrets.sort_by_key(|secret| secret.id());
        let mut checked = std::collections::HashSet::new();
        for secret in secrets {
            let inputs = secret.derived_from();
            let resolved_here = if inputs.is_empty() {
                if secret.policy().transmission == SecretTransmission::Reference {
                    continue;
                }
                vec![secret]
            } else {
                inputs
            };
            for secret in resolved_here {
                if !checked.insert(secret.id()) {
                    continue;
                }
                let Some(scheme) = secret.scheme() else {
                    continue;
                };
                if !sources.contains_key(scheme) {
                    errors.push(LogicError::unknown_secret_scheme(
                        253,
                        secret.name().to_string(),
                        scheme.to_string(),
                    ));
                }
            }
        }
        errors
    }

    pub fn new(
        collection: Arc<Collection>,
        logs_level: LogLevel,
        debug_level: DebugLevel,
    ) -> Arc<Self> {
        let (tracks_sender, tracks_receiver) = unbounded();
        let (continuous_tasks_sender, continuous_tasks_receiver) = unbounded();
        let (logs_sender, logs_receiver) = unbounded();
        let (debug_sender, debug_receiver) = unbounded();
        let (no_more_tracks_sender, no_more_tracks_receiver) = unbounded();
        let (closing_check_sender, closing_check_receiver) = unbounded();

        Arc::new_cyclic(|me| Self {
            collection,
            auto_reference: me.clone(),
            models: RwLock::new(Vec::new()),
            sources: RwLock::new(HashMap::new()),
            secret_sources: RwLock::new(Self::builtin_secret_sources()),
            given_secret_sources: RwLock::new(Vec::new()),
            masking: {
                let masking = Arc::new(Masking::new());
                register_wipe(Arc::downgrade(&masking) as Weak<dyn Wipe>);
                masking
            },
            secret_sources_registration: AtomicBool::new(false),
            duplicate_secret_sources: RwLock::new(Vec::new()),
            launch_secrets: RwLock::new(HashMap::new()),
            secrets_revealing: AtomicBool::new(false),
            builders: RwLock::new(HashMap::new()),
            errors: RwLock::new(Vec::new()),
            main: RwLock::new(None),
            main_id: RwLock::new(None),
            main_build_id: RwLock::new(0),
            main_gen_env: RwLock::new(None),
            main_tracks: RwLock::new(HashMap::new()),
            continuous_tasks_sender,
            continuous_tasks_receiver,
            tracks_counter: Mutex::new(0),
            tracks_info: Mutex::new(HashMap::new()),
            tracks_contexts: std::sync::Mutex::new(HashMap::new()),
            tracks_sender,
            tracks_receiver,
            tracks_running: AtomicUsize::new(0),
            tracks_creating: AtomicUsize::new(0),
            logs_level,
            logs_sender,
            logs_receiver,
            logs_listeners: AsyncRwLock::new(Vec::new()),
            debug_level,
            debug_sender,
            debug_receiver,
            debug_listeners: AsyncRwLock::new(Vec::new()),
            close_at_continuous_end: AtomicBool::new(true),
            continous_ended: AtomicBool::new(false),
            continous_ended_barrier: Barrier::new(2),
            closing: AtomicBool::new(false),
            no_more_tracks_sender,
            no_more_tracks_receiver,
            no_more_tracks_signaled: AtomicBool::new(false),
            has_run_any_track: AtomicBool::new(false),
            continuous_alive: AtomicUsize::new(0),
            continuous_waiting_tracks: AtomicUsize::new(0),
            closing_check_sender,
            closing_check_receiver,
            stopping: AtomicBool::new(false),
            tracks_aborts: SyncMutex::new(HashMap::new()),
            continuous_aborts: SyncMutex::new(Vec::new()),
        })
    }

    pub fn add_model(&self, model: Arc<dyn Model>) -> ModelId {
        let mut models = self.models.write().unwrap();

        if let Some(position) = models.iter().position(|m| Arc::ptr_eq(m, &model)) {
            return position;
        }

        let mut sources = HashMap::new();
        for (name, _) in model.descriptor().sources() {
            sources.insert(name.to_owned(), Vec::new());
        }

        let id: ModelId = models.len();
        models.push(model.clone());

        self.sources.write().unwrap().insert(id, sources);

        self.debug_sender
            .try_send(Event::new(EventKind::ModelAdded {
                model_id: id,
                model: model.descriptor(),
            }))
            .unwrap();

        id
    }

    /// Checks the tracks of the source `entry` with `contexts`, recording in `reached` the
    /// contexts each build of them is reached with.
    fn check_source_entry(
        &self,
        entry: &SourceEntry,
        contexts: Vec<String>,
        reached: &mut HashMap<CheckStep, Vec<Vec<String>>>,
    ) -> LogicResult<()> {
        let mut state = CheckState::default();
        let result = self
            .builder(entry.descriptor.identifier())
            .and_then(|builder| {
                let check = builder
                    .check_dynamic_build(
                        entry.id,
                        CheckEnvironment {
                            contextes: contexts.clone(),
                        },
                        &mut state,
                    )
                    .unwrap();
                let mut result = LogicResult::new_success(());
                result.errors_mut().extend(check.errors);
                result
            });
        let mut sorted = contexts;
        sorted.sort();
        for step in state.checked {
            let known = reached.entry(step).or_default();
            if !known.contains(&sorted) {
                known.push(sorted.clone());
            }
        }
        result
    }

    pub fn add_source(
        &self,
        model_id: ModelId,
        name: &str,
        descriptor: Arc<dyn Treatment>,
        params: HashMap<String, Value>,
        generics: HashMap<String, DataType>,
        build_id: BuildId,
    ) {
        let mut sources = self.sources.write().unwrap();

        let model_sources = sources.get_mut(&model_id).unwrap();

        let sources = model_sources.get_mut(&name.to_string()).unwrap();

        sources.push(SourceEntry {
            descriptor,
            id: build_id,
            params: params.clone(),
            generics: generics.clone(),
        });

        let model = self.models.read().unwrap()[model_id].clone();

        model.invoke_source(name, params, generics);
    }

    pub fn direct(&self, id: &TrackId) -> LogicResult<FeedingInputs> {
        /*let possible_build_result;
        {
            possible_build_result = self
                .main_tracks
                .read()
                .unwrap()
                .get(id)
                .map(|feeding_inputs| feeding_inputs.clone());
        }

        if let Some(dbr) = possible_build_result {
            LogicResult::new_success(dbr)
        } else {
            LogicResult::new_failure(LogicError::no_direct_track(242, id.clone()))
        }*/
        LogicResult::new_success(
            self.main_tracks
                .read()
                .unwrap()
                .get(id)
                .map(|feeding_inputs| feeding_inputs.clone())
                .unwrap_or_default(),
        )
    }

    pub fn builder(&self, identifier: &Identifier) -> LogicResult<Arc<dyn Builder>> {
        let possible_builder;
        {
            possible_builder = self.builders.read().unwrap().get(identifier).cloned();
        }
        if let Some(builder) = possible_builder {
            LogicResult::new_success(builder)
        } else {
            if let Some(entry) = self.collection.get(&identifier.into()) {
                let builder = match entry {
                    CollectionEntry::Model(model) => get_builder_model(
                        self.auto_reference.upgrade().unwrap(),
                        &model.as_buildable(),
                    ),
                    CollectionEntry::Treatment(treatment) => get_builder_treatment(
                        self.auto_reference.upgrade().unwrap(),
                        &treatment.as_buildable(),
                    ),
                    _ => LogicResult::new_failure(
                        LogicError::unavailable_design(19, identifier.clone(), None).into(),
                    ),
                };

                if let Some(builder) = builder.success() {
                    self.builders
                        .write()
                        .unwrap()
                        .insert(identifier.clone(), Arc::clone(builder));
                }

                builder
            } else {
                LogicResult::new_failure(
                    LogicError::unavailable_design(20, identifier.clone(), None).into(),
                )
            }
        }
    }

    pub fn new_input(&self, flow: Flow, track_id: TrackId, details: TransmissionDetails) -> Input {
        match self.debug_level {
            DebugLevel::None => Input::new(flow, track_id, TransmissionDebug::None),
            DebugLevel::Basic => Input::new(
                flow,
                track_id,
                TransmissionDebug::Basic(self.auto_reference.upgrade().unwrap(), details),
            ),
            DebugLevel::Detailed => Input::new(
                flow,
                track_id,
                TransmissionDebug::Detailed(self.auto_reference.upgrade().unwrap(), details),
            ),
        }
    }

    pub fn new_blocked_input(&self, flow: Flow, track_id: TrackId) -> Input {
        let input = Input::new(flow, track_id, TransmissionDebug::None);
        input.close();
        input
    }

    pub fn new_output(
        &self,
        flow: Flow,
        track_id: TrackId,
        details: TransmissionDetails,
    ) -> Output {
        match self.debug_level {
            DebugLevel::None => Output::new(flow, track_id, TransmissionDebug::None),
            DebugLevel::Basic => Output::new(
                flow,
                track_id,
                TransmissionDebug::Basic(self.auto_reference.upgrade().unwrap(), details),
            ),
            DebugLevel::Detailed => Output::new(
                flow,
                track_id,
                TransmissionDebug::Detailed(self.auto_reference.upgrade().unwrap(), details),
            ),
        }
    }

    pub fn send_debug(&self, event: Event) {
        let _ = self.debug_sender.try_send(event);
    }

    pub async fn send_debug_async(&self, event: Event) {
        let _ = self.debug_sender.send(event).await;
    }

    async fn run_tracks(&self) {
        let mut futures = FuturesUnordered::new();

        let tracks_receiver = self.tracks_receiver.clone();
        pin_mut!(tracks_receiver);
        let closing_checks = self.closing_check_receiver.clone();
        pin_mut!(closing_checks);
        let continous_ended_barrier = self.continous_ended_barrier.wait().fuse();
        pin_mut!(continous_ended_barrier);

        async fn track_future(mut track: ExecutionTrack) -> TrackResult {
            let mut non_ok: Vec<ResultStatus> = Vec::new();
            while let Some(r) = track.future.next().await {
                // The `_ =>` is unreachable for now, but will when ResultStatus will be complexified.
                #[allow(unreachable_patterns)]
                match r {
                    ResultStatus::Ok => {}
                    _ => non_ok.push(r.clone()),
                }
            }

            if non_ok.is_empty() {
                TrackResult::AllOk(track.id)
            } else {
                TrackResult::NotAllOk(track.id, non_ok)
            }
        }

        loop {
            select! {
                received_track = tracks_receiver.select_next_some() => {
                    self.has_run_any_track.store(true, Ordering::Relaxed);
                    let _ = self.tracks_running.fetch_add(1, Ordering::Relaxed);
                    let id = received_track.id;
                    let (track, abort) = abortable(track_future(received_track));
                    self.tracks_aborts.lock().unwrap().insert(id, abort.clone());
                    // Stopping may have begun before the abort handle was registered.
                    if self.stopping.load(Ordering::SeqCst) {
                        abort.abort();
                    }
                    futures.push(run(async move { (id, track.await) }));
                },
                (id, result) = futures.select_next_some() => {
                    let _ = self.tracks_running.fetch_sub(1, Ordering::Relaxed);
                    self.tracks_aborts.lock().unwrap().remove(&id);
                    self.tracks_contexts.lock().unwrap().remove(&id);
                    let result = match result {
                        Ok(result) => result,
                        // Stopped, it has no result.
                        Err(Aborted) => {
                            self.check_closing().await;
                            continue;
                        }
                    };
                    let track_info = match result {
                        TrackResult::AllOk(id) => {
                            if let Some(info) = self.tracks_info.lock().await.get_mut(&id) {
                                info.results = Some(result);

                                Some(info.clone())
                            } else {None}
                        }
                        TrackResult::NotAllOk(id, _) => {
                             if let Some(info) = self.tracks_info.lock().await.get_mut(&id) {
                                info.results = Some(result);

                                Some(info.clone())
                            } else {None}
                        }
                    };
                    if let Some(track_info) = track_info {
                        let _ = self.debug_sender.send(Event::new(EventKind::TrackFinished {info: track_info})).await;
                    }
                    self.check_closing().await;
                },
                _result = continous_ended_barrier => {
                    self.check_closing().await;
                },
                () = closing_checks.select_next_some() => {
                    self.check_closing().await;
                },
                complete => break,
            }
        }
    }

    /// Checks whether no more tracks can run, and ends the engine if it should.
    ///
    /// Only called by the tracks loop, so that running tracks are counted in
    /// the same task.
    async fn check_closing(&self) {
        // A track being created counts, as tracks run in parallel: others can end while it
        // is being built. Its creation ends once it is sent, so counting the created ones
        // before the sent ones misses none of them.
        let tracks_creating = self.tracks_creating.load(Ordering::SeqCst);
        let tracks_recv = self.tracks_receiver.len();
        let tracks_run = self.tracks_running.load(Ordering::Relaxed);
        // Continuous tasks create tracks, at any moment: a running one can create some
        // after the others ended, unless it waits for no more tracks itself.
        let continuous_alive = self.continuous_alive.load(Ordering::SeqCst);
        let continuous_waiting = self.continuous_waiting_tracks.load(Ordering::SeqCst);
        let no_more_tracks = self.has_run_any_track.load(Ordering::Relaxed)
            && tracks_creating == 0
            && tracks_recv == 0
            && tracks_run == 0
            && continuous_alive == continuous_waiting;

        if no_more_tracks && !self.no_more_tracks_signaled.swap(true, Ordering::SeqCst) {
            self.no_more_tracks_sender.close();
        }

        if self.auto_end() && self.continous_ended.load(Ordering::Relaxed) && no_more_tracks {
            self.end().await;
        }
    }
}

#[async_trait]
impl Engine for World {
    fn collection(&self) -> Arc<Collection> {
        Arc::clone(&self.collection)
    }

    fn add_secret_source(
        &self,
        scheme: &str,
        source: Arc<dyn SecretSource>,
    ) -> Result<(), SecretError> {
        if self.main_id.read().unwrap().is_some() {
            return Err(SecretError::RegistrationClosed);
        }
        self.given_secret_sources
            .write()
            .unwrap()
            .push((scheme.to_string(), source));
        Ok(())
    }

    fn genesis(&self, entry: &Identifier, mut params: HashMap<String, Value>) -> LogicResult<()> {
        let mut gen_env = GenesisEnvironment::new();

        {
            if self.main_id.read().unwrap().is_some() {
                return LogicResult::new_success(());
            }
        }

        let descriptor = if let Some(CollectionEntry::Treatment(descriptor)) =
            self.collection.get(&entry.into())
        {
            if descriptor.models().len() > 0 {
                return LogicResult::new_failure(LogicError::launch_treatment_expect_model(
                    236,
                    descriptor.identifier().clone(),
                ));
            }
            let non_absolute_launch =
                descriptor.inputs().len() > 0 || descriptor.outputs().len() > 0;
            for (name, param) in descriptor.parameters() {
                if let Some(value) = params.remove(name).filter(|val| {
                    param
                        .described_type()
                        .to_datatype(&HashMap::new())
                        .map(|dt| dt == val.datatype())
                        .unwrap_or(false)
                }) {
                    gen_env.add_variable(name, value);
                } else if param.default().is_some() {
                    continue;
                } else if non_absolute_launch {
                    continue;
                } else {
                    return LogicResult::new_failure(LogicError::launch_wrong_parameter(
                        225,
                        name.clone(),
                    ));
                }
            }
            Arc::clone(descriptor)
        } else {
            return LogicResult::new_failure(LogicError::launch_expect_treatment(
                224,
                Some(entry.clone()),
            ));
        };

        let result = self.builder(entry).and_then(|builder| {
            builder.static_build(HostTreatment::Direct, None, "main".to_string(), &gen_env)
        });
        if let Some(failure) = result.failure() {
            let mut errors = self.errors.write().unwrap();
            errors.append(&mut result.errors().clone());
            errors.push(failure.clone());
            return result.and(LogicResult::new_success(()));
        }

        match result.success().unwrap() {
            StaticBuildResult::Build(b) => *self.main_build_id.write().unwrap() = *b,
            _ => panic!("Cannot make a genesis with something else than a treatment"),
        };

        // Check the tracks of every source: the contexts they need, and that they never loop.
        // Sources inheriting contexts are checked once the builds hosting them are, with each
        // set of contexts those are reached with.
        let mut result = result.and_degrade_failure(LogicResult::new_success(()));
        {
            let models = self.models.read().unwrap();
            let sources = self.sources.read().unwrap();
            let mut reached: HashMap<CheckStep, Vec<Vec<String>>> = HashMap::new();
            let mut pending = Vec::new();
            for (model_id, model_sources) in sources.iter() {
                let model = models.get(*model_id as usize).unwrap().descriptor();

                for (source, entries) in model_sources {
                    let contexts: Vec<String> = model
                        .sources()
                        .get(source)
                        .unwrap()
                        .iter()
                        .map(|context| context.name().to_string())
                        .collect();
                    for entry in entries {
                        if model.source_inherits_contexts(source) {
                            pending.push((contexts.clone(), entry));
                        } else {
                            result = result.and_degrade_failure(self.check_source_entry(
                                entry,
                                contexts.clone(),
                                &mut reached,
                            ));
                        }
                    }
                }
            }

            // Inheriting sources nested in others are checked in later rounds.
            while !pending.is_empty() {
                let mut waiting = Vec::new();
                let count = pending.len();
                for (contexts, entry) in pending {
                    let host = self
                        .builder(entry.descriptor.identifier())
                        .success()
                        .and_then(|builder| builder.check_host(entry.id));
                    let inherited = match &host {
                        Some(host) => reached.get(host).cloned(),
                        None => Some(vec![Vec::new()]),
                    };
                    match inherited {
                        Some(inherited) => {
                            for inherited_contexts in inherited {
                                let mut all_contexts = contexts.clone();
                                all_contexts.extend(
                                    inherited_contexts
                                        .into_iter()
                                        .filter(|context| !contexts.contains(context)),
                                );
                                result = result.and_degrade_failure(self.check_source_entry(
                                    entry,
                                    all_contexts,
                                    &mut reached,
                                ));
                            }
                        }
                        None => waiting.push((contexts, entry)),
                    }
                }
                if waiting.len() == count {
                    // Hosts that no track reaches: their sources get their own contexts only.
                    for (contexts, entry) in waiting {
                        result = result.and_degrade_failure(self.check_source_entry(
                            entry,
                            contexts,
                            &mut reached,
                        ));
                    }
                    break;
                }
                pending = waiting;
            }
        }

        let mut borrowed_errors = self.errors.write().unwrap();
        borrowed_errors.extend(result.errors().clone());

        if result.is_success() {
            if result.errors().is_empty() {
                {
                    self.main.write().unwrap().replace(descriptor);
                    self.main_id.write().unwrap().replace(entry.clone());
                    self.main_gen_env.write().unwrap().replace(gen_env);
                }

                let mut secret_errors = self.prepare_secret_sources();
                if !secret_errors.is_empty() {
                    borrowed_errors.extend(secret_errors.clone());
                    let mut result = LogicResult::new_failure(secret_errors.remove(0));
                    result.errors_mut().extend(secret_errors);
                    return result;
                }

                self.models
                    .read()
                    .unwrap()
                    .iter()
                    .for_each(|m| m.initialize());
                // Reveals only start once every model is initialized, so that no model
                // depends on the order models are initialized in.
                self.secrets_revealing.store(true, Ordering::Relaxed);
                Ok(()).into()
            } else {
                result.and(LogicResult::new_failure(LogicError::erroneous_checks(
                    69, None,
                )))
            }
        } else {
            result
        }
    }

    fn errors(&self) -> LogicErrors {
        self.errors.read().unwrap().clone()
    }

    fn set_auto_end(&self, auto_end: bool) {
        self.close_at_continuous_end
            .store(auto_end, Ordering::Relaxed);
    }

    fn auto_end(&self) -> bool {
        self.close_at_continuous_end.load(Ordering::Relaxed)
    }

    fn log_level(&self) -> LogLevel {
        self.logs_level
    }

    #[cfg(not(target_os = "unknown"))]
    fn add_logs_listener(&self, sender: Sender<Log>) {
        let mut logs_listeners = self.logs_listeners.write_blocking();
        logs_listeners.push(sender);
    }
    #[cfg(target_os = "unknown")]
    fn add_logs_listener(&self, _sender: Sender<Log>) {}

    fn debug_level(&self) -> DebugLevel {
        self.debug_level
    }

    #[cfg(not(target_os = "unknown"))]
    fn add_debug_listener(&self, sender: Sender<Event>) {
        let mut debug_listeners = self.debug_listeners.write_blocking();
        debug_listeners.push(sender);
    }
    #[cfg(target_os = "unknown")]
    fn add_debug_listener(&self, _sender: Sender<Event>) {}

    async fn live(&self) {
        let me = self.auto_reference.upgrade().unwrap();

        // If living is stopped before its end (see `interruption`), logs and debug events
        // still get written out to their listeners, which then end.
        struct CloseOnDrop(Arc<World>);
        impl Drop for CloseOnDrop {
            fn drop(&mut self) {
                self.0.logs_receiver.close();
                self.0.debug_receiver.close();
            }
        }
        let _close_on_drop = CloseOnDrop(Arc::clone(&me));

        let continuum = {
            let me = Arc::clone(&me);
            async move {
                let mut continuous = FuturesUnordered::new();

                while let Ok(c) = me.continuous_tasks_receiver.recv().await {
                    let (c, abort) = abortable(c);
                    me.continuous_aborts.lock().unwrap().push(abort.clone());
                    if me.stopping.load(Ordering::SeqCst) {
                        abort.abort();
                    }
                    continuous.push(run(c));
                }

                let _ = me
                    .debug_sender
                    .send(Event::new(EventKind::ContinuousModelsStarted))
                    .await;
                while let Some(_) = continuous.next().await {
                    me.continuous_alive.fetch_sub(1, Ordering::SeqCst);
                    let _ = me.closing_check_sender.try_send(());
                }

                me.continous_ended.store(true, Ordering::Relaxed);
                let _ = me
                    .debug_sender
                    .send(Event::new(EventKind::ContinuousModelsFinished))
                    .await;
                me.continous_ended_barrier.wait().await;
            }
        };

        let run_tracks = {
            let me = Arc::clone(&me);
            async move {
                me.run_tracks().await;
            }
        };

        let logs_transmission = {
            let me = Arc::clone(&me);
            async move {
                while let Ok(log) = me.logs_receiver.recv().await {
                    let listeners = me.logs_listeners.read().await;
                    for listener in &*listeners {
                        let _ = listener.send(log.clone()).await;
                    }
                }

                let listeners = me.logs_listeners.read().await;
                for listener in &*listeners {
                    listener.close();
                }
            }
        };

        let debug_transmission = {
            let me = Arc::clone(&me);
            async move {
                while let Ok(event) = me.debug_receiver.recv().await {
                    let listeners = me.debug_listeners.read().await;
                    for listener in &*listeners {
                        let _ = listener.send(event.clone()).await;
                    }
                }

                let listeners = me.debug_listeners.read().await;
                for listener in &*listeners {
                    listener.close();
                }
            }
        };

        // TODO for WASM
        #[cfg(not(target_os = "unknown"))]
        let (logs_transmission, debug_transmission) = (
            crate::runtime::spawn(logs_transmission),
            crate::runtime::spawn(debug_transmission),
        );

        self.continuous_tasks_sender.close();

        join!(continuum, run_tracks);

        me.logs_receiver.close();
        me.debug_receiver.close();

        // Wait for the transmission tasks to actually forward every already-emitted
        // log/debug event to all registered listeners and close those listeners, so
        // callers that treat `live()` returning as "everything has been delivered"
        // (e.g. reporting listeners, or an "ended" signal sent right after) are correct.
        join!(logs_transmission, debug_transmission);

        // Nothing can be logged anymore, revealed values are not needed for masking.
        me.masking.clear();
    }

    async fn instanciate(&self, callback: Option<DirectCreationCallback>) -> LogicResult<()> {
        let main;
        let main_id;
        let main_build_id;
        {
            if let (Some(descriptor), Some(identifier)) = (
                self.main.read().unwrap().as_ref(),
                self.main_id.read().unwrap().as_ref(),
            ) {
                main = Arc::clone(descriptor);
                main_id = identifier.clone();
                main_build_id = *self.main_build_id.read().unwrap();
            } else {
                return LogicResult::new_failure(LogicError::launch_expect_treatment(231, None));
            }
        }

        let track_id;
        {
            let mut counter = self.tracks_counter.lock().await;
            track_id = *counter;
            *counter = track_id + 1;
            self.tracks_creating.fetch_add(1, Ordering::SeqCst);
        }

        let contextual_environment = ContextualEnvironment::new(track_id);

        let mut inputs = HashMap::new();
        for (name, descriptor) in main.outputs() {
            let input = Input::new(*descriptor.flow(), track_id, TransmissionDebug::None); //self.new_input(*descriptor.flow());
            inputs.insert(name.clone(), input);
        }
        {
            self.main_tracks.write().unwrap().insert(
                track_id,
                inputs
                    .iter()
                    .map(|(name, input)| (name.clone(), vec![input.clone()]))
                    .collect(),
            );
        }

        let mut track_futures: Vec<TrackFuture> = Vec::new();
        let mut outputs: HashMap<String, Output> = HashMap::new();
        {
            let build_result = self
                .builder(&main_id)
                .success()
                .unwrap()
                .dynamic_build(
                    main_build_id,
                    main.inputs().keys().cloned().collect(),
                    &contextual_environment,
                )
                .unwrap();

            track_futures.extend(build_result.prepared_futures);

            for (input_name, mut input_transmitters) in build_result.feeding_inputs {
                match outputs.entry(input_name.clone()) {
                    Entry::Vacant(e) => {
                        let e = e.insert(Output::from(input_transmitters.pop().unwrap()));
                        e.add_transmission(&input_transmitters);
                    }
                    Entry::Occupied(e) => {
                        e.get().add_transmission(&input_transmitters);
                    }
                }
            }
        }

        let super_futures = if let Some(callback) = callback {
            let outputs = outputs
                .into_iter()
                .map(|(name, output)| (name, Box::new(output) as Box<dyn ExecutiveOutput>))
                .collect();
            let inputs = inputs
                .into_iter()
                .map(|(name, input)| (name, Box::new(input) as Box<dyn ExecutiveInput>))
                .collect();
            callback(outputs, inputs)
        } else {
            Vec::new()
        };

        track_futures.extend(super_futures);

        let info_track = InfoTrack::new(track_id, None, 0);
        let execution_track = ExecutionTrack::new(track_id, 0, track_futures.into_iter().collect());
        self.tracks_info
            .lock()
            .await
            .insert(track_id, info_track.clone());
        let _ = self.tracks_sender.send(execution_track).await;
        self.tracks_creating.fetch_sub(1, Ordering::SeqCst);
        let _ = self
            .debug_sender
            .send(Event::new(EventKind::TrackAdded {
                info: info_track,
                creation: TrackCreation::Direct,
            }))
            .await;

        LogicResult::new_success(())
    }

    /*
        TODO
        Probably prepare a distinction between "closing", that ends the program and let all stored tracks to finish (even create new ones?),
        and termination, that jut allows already running tracks to finish and ends models.
    */
    async fn stop(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        self.end().await;
        for abort in self.tracks_aborts.lock().unwrap().values() {
            abort.abort();
        }
        for abort in self.continuous_aborts.lock().unwrap().iter() {
            abort.abort();
        }
    }

    async fn end(&self) {
        if !self.closing.load(Ordering::Relaxed) {
            self.models
                .read()
                .unwrap()
                .iter()
                .for_each(|m| m.shutdown());
            self.secret_sources
                .read()
                .unwrap()
                .values()
                .for_each(|source| source.shutdown());
            self.tracks_sender.close();
            self.closing_check_sender.close();
            self.closing.store(true, Ordering::Relaxed);
        }
    }

    async fn check_secrets(&self, secrets: Vec<(String, Secret)>) -> LogicResult<()> {
        // Checking gives the value to no one, so the access is not recorded.
        let host = self.secrets_host();
        let mut errors = Vec::new();
        for (parameter, secret) in secrets {
            if let Err(error) = check_secret_resolution(&*host, &secret).await {
                errors.push(LogicError::unresolvable_secret(
                    251,
                    parameter,
                    error.to_string(),
                ));
            }
        }

        if errors.is_empty() {
            LogicResult::new_success(())
        } else {
            let failure = errors.remove(0);
            let mut result = LogicResult::new_failure(failure);
            result.errors_mut().extend(errors);
            result
        }
    }

    async fn log(&self, level: LogLevel, label: String, message: String) {
        ExecutiveWorld::log(self, level, label, message, None).await
    }

    fn secrets_access(
        &self,
        element: Identifier,
        label: Option<String>,
        track_id: Option<TrackId>,
    ) -> SecretsAccess {
        SecretsAccess::new(&self.secrets_host(), element, label, track_id)
    }
}

#[async_trait]
impl ExecutiveWorld for World {
    fn collection(&self) -> Arc<Collection> {
        Arc::clone(&self.collection)
    }

    fn add_continuous_task(&self, task: ContinuousFuture) {
        if self.continuous_tasks_sender.try_send(task).is_ok() {
            self.continuous_alive.fetch_add(1, Ordering::SeqCst);
        }
    }

    async fn create_track(
        &self,
        id: ModelId,
        source: &str,
        params: &HashMap<String, Value>,
        generics: Option<&HashMap<String, DataType>>,
        contexts: Vec<Arc<dyn ExecutiveContext>>,
        parent_track: Option<TrackId>,
        callback: Option<TrackCreationCallback>,
    ) {
        let track_id;
        {
            let mut counter = self.tracks_counter.lock().await;
            track_id = *counter;
            *counter = track_id + 1;
            self.tracks_creating.fetch_add(1, Ordering::SeqCst);
        }

        // Tracks of sources inheriting contexts get those of their parent, then their own, an own
        // context replacing an inherited one of the same name.
        let inherits = self.models.read().unwrap()[id]
            .descriptor()
            .source_inherits_contexts(source);
        let contexts = match parent_track.filter(|_| inherits) {
            Some(parent) => {
                let mut inherited = self
                    .tracks_contexts
                    .lock()
                    .unwrap()
                    .get(&parent)
                    .cloned()
                    .unwrap_or_default();
                inherited.retain(|context| {
                    !contexts
                        .iter()
                        .any(|own| own.descriptor().name() == context.descriptor().name())
                });
                inherited.extend(contexts);
                inherited
            }
            None => contexts,
        };
        if !contexts.is_empty() {
            self.tracks_contexts
                .lock()
                .unwrap()
                .insert(track_id, contexts.clone());
        }

        let mut track_futures: Vec<TrackFuture> = Vec::new();
        let mut outputs: HashMap<String, Output> = HashMap::new();

        {
            let borrowed_sources = self.sources.read().unwrap();

            let model_sources = borrowed_sources.get(&id).unwrap();

            let entries = model_sources.get(source).unwrap();

            let mut contextual_environment = ContextualEnvironment::new(track_id);

            contexts.iter().for_each(|context| {
                contextual_environment.add_context(context.descriptor().name(), context.clone())
            });

            // Entries of generic sources are only built for the types asked, if any.
            for entry in entries {
                if &entry.params == params
                    && generics.map_or(true, |generics| &entry.generics == generics)
                {
                    let build_result = self
                        .builder(entry.descriptor.identifier())
                        .success()
                        .unwrap()
                        .dynamic_build(
                            entry.id,
                            entry.descriptor.inputs().keys().cloned().collect(),
                            &contextual_environment,
                        )
                        .unwrap();

                    track_futures.extend(build_result.prepared_futures);

                    for (input_name, mut input_transmitters) in build_result.feeding_inputs {
                        match outputs.entry(input_name) {
                            Entry::Vacant(e) => {
                                let e = e.insert(Output::from(input_transmitters.pop().unwrap()));
                                e.add_transmission(&input_transmitters);
                            }
                            Entry::Occupied(e) => {
                                e.get().add_transmission(&input_transmitters);
                            }
                        }
                    }
                }
            }
        }

        let model_futures = if let Some(callback) = callback {
            callback(Box::new(Outputs::new(outputs)))
        } else {
            Vec::new()
        };

        track_futures.extend(model_futures);

        let ancestry = if let Some(parent) = parent_track {
            self.tracks_info
                .lock()
                .await
                .get(&parent)
                .unwrap()
                .ancestry_level
                + 1
        } else {
            0
        };

        let info_track = InfoTrack::new(track_id, parent_track, ancestry);
        let execution_track =
            ExecutionTrack::new(track_id, ancestry, track_futures.into_iter().collect());
        self.tracks_info
            .lock()
            .await
            .insert(track_id, info_track.clone());
        let _ = self.tracks_sender.send(execution_track).await;
        self.tracks_creating.fetch_sub(1, Ordering::SeqCst);
        let _ = self
            .debug_sender
            .send(Event::new(EventKind::TrackAdded {
                info: info_track,
                creation: TrackCreation::Source {
                    source: source.to_string(),
                    model_id: id,
                    parameters: params.clone(),
                    contexts,
                },
            }))
            .await;
    }

    async fn log(
        &self,
        level: LogLevel,
        label: String,
        message: String,
        track_id: Option<TrackId>,
    ) {
        let log = Log {
            level,
            label: self.masking.mask(&label).into_owned(),
            message: self.masking.mask(&message).into_owned(),
            track_id,
            timestamp: Utc::now(),
            run_id: Some(*crate::execution_run_id()),
            group_id: Some(*crate::execution_group_id()),
        };
        let _ = self.logs_sender.send(log).await;
    }

    async fn inject_log(&self, mut log: Log) -> Result<(), ()> {
        log.label = self.masking.mask(&log.label).into_owned();
        log.message = self.masking.mask(&log.message).into_owned();
        self.logs_sender.send(log).await.map_err(|_| ())
    }

    async fn inject_debug(&self, run_id: Uuid, mut event: Box<dyn DistantEvent>) -> Result<(), ()> {
        event.mask_texts(&|text| self.masking.mask(text));
        self.debug_sender
            .send(Event::new(EventKind::Distant {
                run_id,
                event: Arc::from(event),
            }))
            .await
            .map_err(|_| ())
    }

    async fn wait_no_more_tracks(&self) {
        /// Counts a continuous task as waiting until it stops waiting.
        struct Waiting<'a>(&'a AtomicUsize);
        impl Drop for Waiting<'_> {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::SeqCst);
            }
        }

        self.continuous_waiting_tracks
            .fetch_add(1, Ordering::SeqCst);
        let _waiting = Waiting(&self.continuous_waiting_tracks);
        let _ = self.closing_check_sender.try_send(());

        let _ = self.no_more_tracks_receiver.recv().await;
    }
}

#[async_trait]
impl SecretsHost for World {
    fn secret_source(&self, scheme: &str) -> Option<Arc<dyn SecretSource>> {
        self.secret_sources.read().unwrap().get(scheme).cloned()
    }

    fn register_secret_source(
        &self,
        scheme: &str,
        source: Arc<dyn SecretSource>,
    ) -> Result<(), SecretError> {
        if !self.secret_sources_registration.load(Ordering::Relaxed) {
            return Err(SecretError::RegistrationClosed);
        }
        match self
            .secret_sources
            .write()
            .unwrap()
            .entry(scheme.to_string())
        {
            Entry::Occupied(_) => {
                self.duplicate_secret_sources
                    .write()
                    .unwrap()
                    .push(scheme.to_string());
                Err(SecretError::SourceAlreadyRegistered(scheme.to_string()))
            }
            Entry::Vacant(entry) => {
                for (name, value) in source.masked_values() {
                    self.masking.add(&name, &value);
                }
                entry.insert(source);
                Ok(())
            }
        }
    }

    fn add_masked_value(&self, secret_name: &str, value: &Value) {
        self.masking.add(secret_name, value);
    }

    fn revealed_values(&self) -> Option<Arc<dyn RevealedValues>> {
        Some(Arc::clone(&self.masking) as Arc<dyn RevealedValues>)
    }

    fn revealing(&self) -> bool {
        self.secrets_revealing.load(Ordering::Relaxed)
    }

    async fn secret_audit(&self, audit: SecretAudit) {
        // Reveals and transmissions are only recorded as debug events.
        if matches!(
            audit.outcome,
            SecretAuditOutcome::Denied(_) | SecretAuditOutcome::ResolveFailed(_)
        ) {
            ExecutiveWorld::log(
                self,
                LogLevel::Error,
                "secret".to_string(),
                audit.to_string(),
                audit.track_id,
            )
            .await;
        }

        let SecretAudit {
            secret_id,
            secret_name,
            element,
            label,
            track_id,
            outcome,
        } = audit;
        let kind = match outcome {
            SecretAuditOutcome::Revealed => EventKind::SecretRevealed {
                secret_id,
                secret_name,
                element,
                label,
                track_id,
            },
            SecretAuditOutcome::Transmitted(transmission) => EventKind::SecretTransmitted {
                secret_id,
                secret_name,
                element,
                label,
                track_id,
                transmission: transmission.to_string(),
            },
            SecretAuditOutcome::Denied(reason) => EventKind::SecretDenied {
                secret_id,
                secret_name,
                element,
                label,
                track_id,
                reason,
            },
            SecretAuditOutcome::ResolveFailed(error) => EventKind::SecretResolveFailed {
                secret_id,
                secret_name,
                element,
                label,
                track_id,
                error,
            },
        };
        let _ = self.debug_sender.send(Event::new(kind)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melodium_common::descriptor::DataType;
    use melodium_common::executive::{SecretOrigin, SecretPolicy, SecretReveal};
    use smol::block_on;

    #[derive(Debug)]
    struct TestSource;

    #[async_trait]
    impl SecretSource for TestSource {
        async fn resolve(&self, _path: &str, _datatype: &DataType) -> Result<Value, String> {
            Ok(Value::String("resolved".to_string()))
        }
    }

    fn world() -> Arc<World> {
        World::new(
            Arc::new(Collection::new()),
            LogLevel::Info,
            DebugLevel::None,
        )
    }

    /// Sends a track made of `future` to be run by `world`.
    fn send_track(
        world: &World,
        id: TrackId,
        future: impl Future<Output = ResultStatus> + Send + 'static,
    ) {
        let futures = FuturesUnordered::new();
        futures.push(Box::new(Box::pin(future)) as TrackFuture);
        block_on(
            world
                .tracks_sender
                .send(ExecutionTrack::new(id, 0, futures)),
        )
        .unwrap();
    }

    #[test]
    fn tracks_run_on_the_thread_pool_in_parallel() {
        use std::time::{Duration, Instant};
        let world = world();
        let runs = Arc::new(SyncMutex::new(Vec::new()));
        for id in 0..2 {
            let runs = Arc::clone(&runs);
            send_track(&world, id, async move {
                let start = Instant::now();
                // Computing without awaiting holds the thread running the track.
                std::thread::sleep(Duration::from_millis(300));
                runs.lock()
                    .unwrap()
                    .push((std::thread::current().id(), start, Instant::now()));
                ResultStatus::Ok
            });
        }
        block_on(async {
            world.end().await;
            world.live().await;
        });

        let runs = runs.lock().unwrap();
        assert_eq!(runs.len(), 2);
        let caller = std::thread::current().id();
        assert!(runs.iter().all(|(thread, _, _)| *thread != caller));
        if std::thread::available_parallelism().map_or(1, |cores| cores.get()) > 1 {
            let (_, first_start, first_end) = runs[0];
            let (_, second_start, second_end) = runs[1];
            assert!(
                first_start < second_end && second_start < first_end,
                "the tracks did not run at the same time"
            );
        }
    }

    #[test]
    fn tracks_being_created_keep_the_engine_from_having_no_more_tracks() {
        let world = world();
        world.has_run_any_track.store(true, Ordering::SeqCst);
        world.tracks_creating.store(1, Ordering::SeqCst);
        block_on(world.check_closing());
        assert!(!world.no_more_tracks_receiver.is_closed());

        world.tracks_creating.store(0, Ordering::SeqCst);
        block_on(world.check_closing());
        assert!(world.no_more_tracks_receiver.is_closed());
    }

    #[test]
    fn continuous_tasks_not_waiting_keep_the_engine_from_having_no_more_tracks() {
        let world = world();
        world.has_run_any_track.store(true, Ordering::SeqCst);
        world.continuous_alive.store(2, Ordering::SeqCst);
        world.continuous_waiting_tracks.store(1, Ordering::SeqCst);
        block_on(world.check_closing());
        assert!(!world.no_more_tracks_receiver.is_closed());

        world.continuous_alive.store(1, Ordering::SeqCst);
        block_on(world.check_closing());
        assert!(world.no_more_tracks_receiver.is_closed());
    }

    #[test]
    fn waiting_for_no_more_tracks_lasts_until_other_continuous_tasks_created_theirs() {
        use std::time::Duration;

        let world = world();
        // A first track ends before the late one is created.
        send_track(&world, 0, async { ResultStatus::Ok });

        let late_track_ran = Arc::new(AtomicBool::new(false));
        let released_after_late_track = Arc::new(AtomicBool::new(false));
        {
            let world = Arc::clone(&world);
            let late_track_ran = Arc::clone(&late_track_ran);
            let released_after_late_track = Arc::clone(&released_after_late_track);
            world
                .clone()
                .add_continuous_task(Box::new(Box::pin(async move {
                    world.wait_no_more_tracks().await;
                    released_after_late_track
                        .store(late_track_ran.load(Ordering::SeqCst), Ordering::SeqCst);
                })));
        }
        {
            let world = Arc::clone(&world);
            let late_track_ran = Arc::clone(&late_track_ran);
            world
                .clone()
                .add_continuous_task(Box::new(Box::pin(async move {
                    smol::Timer::after(Duration::from_millis(300)).await;
                    send_track(&world, 1, async move {
                        late_track_ran.store(true, Ordering::SeqCst);
                        ResultStatus::Ok
                    });
                })));
        }

        let ended = block_on(smol::future::or(
            async {
                world.live().await;
                true
            },
            async {
                smol::Timer::after(Duration::from_secs(10)).await;
                false
            },
        ));
        assert!(ended, "live did not end");
        assert!(late_track_ran.load(Ordering::SeqCst));
        assert!(released_after_late_track.load(Ordering::SeqCst));
    }

    #[test]
    fn stopping_drops_tracks_and_continuous_tasks() {
        use std::time::Duration;

        /// Sets its flag when dropped.
        struct Dropped(Arc<AtomicBool>);
        impl Drop for Dropped {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }

        let world = world();
        let track_dropped = Arc::new(AtomicBool::new(false));
        let task_dropped = Arc::new(AtomicBool::new(false));
        let guard = Dropped(Arc::clone(&track_dropped));
        send_track(&world, 0, async move {
            let _guard = guard;
            futures::future::pending::<()>().await;
            ResultStatus::Ok
        });
        let guard = Dropped(Arc::clone(&task_dropped));
        world.add_continuous_task(Box::new(Box::pin(async move {
            let _guard = guard;
            futures::future::pending::<()>().await;
        })));

        let ended = block_on(smol::future::or(
            async {
                join!(world.live(), async {
                    smol::Timer::after(Duration::from_millis(200)).await;
                    world.stop().await;
                });
                true
            },
            async {
                smol::Timer::after(Duration::from_secs(10)).await;
                false
            },
        ));
        assert!(ended, "live did not end once stopped");
        assert!(track_dropped.load(Ordering::SeqCst));
        assert!(task_dropped.load(Ordering::SeqCst));
    }

    fn secret(origin: SecretOrigin, transmission: SecretTransmission) -> Secret {
        Secret::new(
            "test".to_string(),
            DataType::String,
            SecretPolicy {
                transmission,
                reveal: SecretReveal::Any,
                plain_reveal: true,
            },
            origin,
        )
        .unwrap()
    }

    #[test]
    fn sources_are_registered_only_once_and_while_genesis_asks() {
        let world = world();
        let host = world.secrets_host();
        assert_eq!(
            host.register_secret_source("test", Arc::new(TestSource)),
            Err(SecretError::RegistrationClosed)
        );

        world
            .secret_sources_registration
            .store(true, Ordering::Relaxed);
        assert_eq!(
            host.register_secret_source("test", Arc::new(TestSource)),
            Ok(())
        );
        assert_eq!(
            host.register_secret_source("test", Arc::new(TestSource)),
            Err(SecretError::SourceAlreadyRegistered("test".to_string()))
        );
        #[cfg(feature = "environment")]
        assert_eq!(
            host.register_secret_source("env", Arc::new(TestSource)),
            Err(SecretError::SourceAlreadyRegistered("env".to_string()))
        );

        let mut expected = vec!["D0252: A secret source is already registered for 'test:'"];
        #[cfg(feature = "environment")]
        expected.push("D0252: A secret source is already registered for 'env:'");
        assert_eq!(
            world
                .prepare_secret_sources()
                .iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            host.register_secret_source("other", Arc::new(TestSource)),
            Err(SecretError::RegistrationClosed)
        );
    }

    #[derive(Debug, Default)]
    struct ShutdownSource(AtomicBool);

    #[async_trait]
    impl SecretSource for ShutdownSource {
        async fn resolve(&self, _path: &str, _datatype: &DataType) -> Result<Value, String> {
            Err("unused".to_string())
        }

        fn shutdown(&self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    #[test]
    fn given_sources_are_registered_before_the_ones_of_models() {
        let world = world();
        let host = world.secrets_host();
        let given = Arc::new(ShutdownSource::default());
        assert_eq!(
            world.add_secret_source("given", Arc::clone(&given) as Arc<dyn SecretSource>),
            Ok(())
        );
        assert_eq!(
            world.add_secret_source("twice", Arc::new(TestSource)),
            Ok(())
        );
        assert_eq!(
            world.add_secret_source("twice", Arc::new(TestSource)),
            Ok(())
        );
        assert!(host.secret_source("given").is_none());

        assert_eq!(
            world
                .prepare_secret_sources()
                .iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>(),
            vec!["D0252: A secret source is already registered for 'twice:'"]
        );
        assert!(host.secret_source("given").is_some());

        // Models register theirs within the same window, after the given ones.
        world
            .secret_sources_registration
            .store(true, Ordering::Relaxed);
        assert_eq!(
            host.register_secret_source("given", Arc::new(TestSource)),
            Err(SecretError::SourceAlreadyRegistered("given".to_string()))
        );

        // Once genesis started, sources are not given anymore.
        world
            .main_id
            .write()
            .unwrap()
            .replace("test::main".parse().unwrap());
        assert_eq!(
            world.add_secret_source("late", Arc::new(TestSource)),
            Err(SecretError::RegistrationClosed)
        );

        // Ending the engine shuts the sources down.
        assert!(!given.0.load(Ordering::Relaxed));
        block_on(world.end());
        assert!(given.0.load(Ordering::Relaxed));
    }

    #[test]
    fn launch_secrets_need_a_source_unless_sent_by_reference() {
        let world = world();
        let local = secret(
            SecretOrigin::Locator("nosuch:local".to_string()),
            SecretTransmission::Local,
        );
        let value = secret(
            SecretOrigin::Locator("nosuch:value".to_string()),
            SecretTransmission::Value,
        );
        let reference = secret(
            SecretOrigin::Locator("nosuch:reference".to_string()),
            SecretTransmission::Reference,
        );
        let inline = secret(
            SecretOrigin::Inline(Value::String("inline".to_string())),
            SecretTransmission::Local,
        );
        world.add_launch_secrets(&[
            Value::Secret(local),
            Value::Vec(vec![Value::Secret(value)]),
            Value::Option(Some(Box::new(Value::Secret(reference)))),
            Value::Secret(inline),
        ]);

        let errors = world.prepare_secret_sources();
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors.iter().all(|error| error
            .to_string()
            .starts_with("D0253: Secret 'test' is located in 'nosuch:'")));
    }

    #[derive(Debug)]
    struct Concatenation;

    impl melodium_common::executive::SecretDerivation for Concatenation {
        fn derive(&self, inputs: &[Value]) -> Result<Value, String> {
            Ok(Value::String(
                inputs
                    .iter()
                    .map(|value| value.to_string())
                    .collect::<String>(),
            ))
        }
    }

    #[test]
    fn derived_secrets_need_sources_for_every_input() {
        let world = world();
        let reference = secret(
            SecretOrigin::Locator("nosuch:reference".to_string()),
            SecretTransmission::Reference,
        );
        let inline = secret(
            SecretOrigin::Inline(Value::String("inline".to_string())),
            SecretTransmission::Reference,
        );
        let derived = secret(
            SecretOrigin::Derived {
                inputs: vec![reference, inline],
                derivation: Arc::new(Concatenation),
            },
            SecretTransmission::Reference,
        );
        world.add_launch_secrets(&[Value::Secret(derived)]);

        // The reference input would not be checked alone, but the derived secret
        // is resolved by this engine.
        assert_eq!(
            world
                .prepare_secret_sources()
                .iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>(),
            vec!["D0253: Secret 'test' is located in 'nosuch:', for which no source is registered on this engine"]
        );
    }

    #[test]
    fn secrets_are_revealed_once_every_model_is_initialized() {
        let world = world();
        let access = SecretsAccess::new(
            &world.secrets_host(),
            "test::Element".parse().unwrap(),
            None,
            None,
        );
        let inline = secret(
            SecretOrigin::Inline(Value::String("inline".to_string())),
            SecretTransmission::Local,
        );

        assert_eq!(
            block_on(access.reveal(&inline, |value| value.clone())),
            Err(SecretError::Denied(
                "secrets are only revealed once every model is initialized".to_string()
            ))
        );
        world.secrets_revealing.store(true, Ordering::Relaxed);
        assert_eq!(
            block_on(access.reveal(&inline, |value| value.clone())),
            Ok(Value::String("inline".to_string()))
        );
    }
}

#[cfg(test)]
mod masking_tests {
    use super::*;
    use smol::block_on;
    use std::{any::Any, borrow::Cow};

    #[derive(Debug)]
    struct TextEvent(String);

    impl DistantEvent for TextEvent {
        fn mask_texts(&mut self, mask: &dyn Fn(&str) -> Cow<'_, str>) {
            self.0 = mask(&self.0).into_owned();
        }

        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    #[test]
    fn remote_logs_and_debug_texts_are_masked() {
        let world = World::new(
            Arc::new(Collection::new()),
            LogLevel::Info,
            DebugLevel::Basic,
        );
        SecretsHost::add_masked_value(
            &*world,
            "token",
            &Value::String("remote-sentinel-token".to_string()),
        );

        block_on(async {
            ExecutiveWorld::log(
                &*world,
                LogLevel::Error,
                "local".to_string(),
                "refused remote-sentinel-token".to_string(),
                None,
            )
            .await;
            ExecutiveWorld::inject_log(
                &*world,
                Log {
                    level: LogLevel::Error,
                    label: "remote".to_string(),
                    message: "refused remote-sentinel-token".to_string(),
                    track_id: None,
                    timestamp: Utc::now(),
                    run_id: None,
                    group_id: None,
                },
            )
            .await
            .unwrap();
            ExecutiveWorld::inject_debug(
                &*world,
                Uuid::new_v4(),
                Box::new(TextEvent(
                    "remote \"sentinel\"\nremote-sentinel-token".to_string(),
                )),
            )
            .await
            .unwrap();
        });

        for _ in 0..2 {
            let log = world.logs_receiver.try_recv().unwrap();
            assert_eq!(log.message, "refused <secret \"token\">");
        }
        match world.debug_receiver.try_recv().unwrap().kind {
            EventKind::Distant { event, .. } => {
                let event = event.as_any().downcast_ref::<TextEvent>().unwrap();
                assert_eq!(event.0, "remote \"sentinel\"\n<secret \"token\">")
            }
            other => panic!("distant event expected, got {:?}", other),
        }
    }
}
