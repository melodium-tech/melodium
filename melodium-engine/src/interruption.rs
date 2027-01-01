//! Interruption of the process by signals.
//!
//! On Unix, SIGINT, SIGTERM and SIGHUP ask the engine to end. Running tracks get a grace
//! period to finish, and a second signal or the end of the grace period stops them.
//! Once the engine has ended, the process writes its logs and reports out: a signal then
//! gives it `FLUSH_TIMEOUT` to do so before it exits.
//!
//! On Windows, as a best effort, the console control events do the same: Ctrl+C and
//! Ctrl+Break, as well as the closing of the console, logoff and shutdown. Windows ends
//! the process a few seconds after these last three, so running tracks get a shorter
//! grace period then.

use crate::engine::Engine;
use core::time::Duration;
#[cfg(unix)]
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

static LAST_ENDING: Mutex<Option<Ending>> = Mutex::new(None);

/// Gives the last interruption handled by `live_until_interrupted` in this process.
pub fn last_interruption() -> Option<Interruption> {
    match last_ending() {
        Some(Ending::Interrupted(interruption)) => Some(interruption),
        _ => None,
    }
}

/// Gives what made `live_within` end the last engine before it did by itself, in this process.
pub fn last_ending() -> Option<Ending> {
    *LAST_ENDING.lock().unwrap()
}

/// Time given to write logs and reports out once the process is interrupted.
pub const FLUSH_TIMEOUT: Duration = Duration::from_secs(5);

/// What made an engine end before it did by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// The process was interrupted.
    Interrupted(Interruption),
    /// The engine reached the duration it was given.
    Expired {
        /// Whether running tracks were stopped, as they did not finish within the grace period.
        stopped: bool,
    },
}

impl Ending {
    /// Exit code of a process whose engine ended this way: the one of the interruption, or 124,
    /// as `timeout` gives, at the end of its duration.
    pub fn exit_code(&self) -> i32 {
        match self {
            Ending::Interrupted(interruption) => interruption.exit_code(),
            Ending::Expired { .. } => 124,
        }
    }

    /// Whether running tracks were stopped.
    pub fn stopped(&self) -> bool {
        match self {
            Ending::Interrupted(interruption) => matches!(interruption, Interruption::Stopped(_)),
            Ending::Expired { stopped } => *stopped,
        }
    }
}

/// How the engine stopped after an interruption.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interruption {
    /// Running tracks finished within the grace period.
    Ended(i32),
    /// Running tracks were stopped, by a second signal or at the end of the grace period.
    Stopped(i32),
}

impl Interruption {
    /// Signal that interrupted the process, or console control event on Windows.
    pub fn signal(&self) -> i32 {
        match self {
            Interruption::Ended(signal) | Interruption::Stopped(signal) => *signal,
        }
    }

    /// Conventional exit code for a process interrupted by this signal: 128 plus the
    /// signal number on Unix, `STATUS_CONTROL_C_EXIT` on Windows.
    pub fn exit_code(&self) -> i32 {
        #[cfg(windows)]
        {
            console::STATUS_CONTROL_C_EXIT
        }
        #[cfg(not(windows))]
        {
            128 + self.signal()
        }
    }
}

/// Gives the name of an interrupting signal.
pub fn signal_name(signal: i32) -> String {
    #[cfg(unix)]
    {
        use async_signal::Signal;
        for (known, name) in [
            (Signal::Int, "SIGINT"),
            (Signal::Term, "SIGTERM"),
            (Signal::Hup, "SIGHUP"),
        ] {
            if signal == known as i32 {
                return name.to_string();
            }
        }
    }
    #[cfg(windows)]
    {
        if let Some(name) = console::event_name(signal) {
            return name.to_string();
        }
    }
    format!("signal {signal}")
}

/// Lives `engine` until it ends, or until the process is interrupted.
///
/// On a first interruption, the engine is asked to end, and running tracks get `grace` to
/// finish. A second interruption, or the end of `grace`, stops them right away: their
/// futures are dropped, which kills the child processes they own (see process-mel).
///
/// Once the engine has ended, signals still end the process until it exits by itself: it does so
/// `FLUSH_TIMEOUT` after one is received, whatever keeps it running, with the exit code of an
/// interrupted process.
///
/// Gives how the engine stopped if the process was interrupted. Signals are handled on
/// Unix, and console control events on Windows; elsewhere the engine just lives until it
/// ends.
pub async fn live_until_interrupted(
    engine: &Arc<dyn Engine>,
    grace: Duration,
) -> Option<Interruption> {
    match live_within(engine, grace, None).await {
        Some(Ending::Interrupted(interruption)) => Some(interruption),
        _ => None,
    }
}

/// Same as `live_until_interrupted`, for `limit` at most.
///
/// At the end of `limit`, the engine ends as on a first interruption: running tracks get `grace`
/// to finish, then are stopped. Ignored where signals are not handled, as there is no timer.
pub async fn live_within(
    engine: &Arc<dyn Engine>,
    grace: Duration,
    limit: Option<Duration>,
) -> Option<Ending> {
    #[cfg(any(unix, windows))]
    {
        let mut interruptions = Interruptions::listen();
        let ending = live_interruptible(engine, grace, limit, &mut interruptions).await;
        if let Some(interruptions) = interruptions {
            interruptions.close(match ending {
                Some(Ending::Interrupted(interruption)) => Some(interruption.signal()),
                _ => None,
            });
        }
        if ending.is_some() {
            *LAST_ENDING.lock().unwrap() = ending;
        }
        ending
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (grace, limit);
        engine.live().await;
        None
    }
}

/// Gives the next interruption, never if there is none.
#[cfg(any(unix, windows))]
async fn next_interruption(interruptions: &mut Option<Interruptions>) -> i32 {
    if let Some(interruptions) = interruptions {
        if let Some(signal) = interruptions.next().await {
            return signal;
        }
    }
    std::future::pending().await
}

#[cfg(any(unix, windows))]
async fn live_interruptible(
    engine: &Arc<dyn Engine>,
    grace: Duration,
    limit: Option<Duration>,
    interruptions: &mut Option<Interruptions>,
) -> Option<Ending> {
    use futures::{pin_mut, select, FutureExt};
    use melodium_common::executive::Level;

    let live = engine.live().fuse();
    pin_mut!(live);

    // None at the end of the limit.
    let signal = {
        let next = next_interruption(interruptions).fuse();
        let limit = async {
            match limit {
                Some(limit) => smol::Timer::after(limit).await,
                None => std::future::pending().await,
            }
        }
        .fuse();
        pin_mut!(next, limit);
        select! {
            _ = live => return None,
            signal = next => Some(signal),
            _ = limit => None,
        }
    };

    let grace = signal.map_or(grace, |signal| Interruptions::grace(signal, grace));
    let (level, reason) = match signal {
        Some(signal) => (
            Level::Warning,
            format!("interrupted by {}", signal_name(signal)),
        ),
        None => (
            Level::Error,
            format!(
                "maximum duration of {} seconds reached",
                limit.unwrap_or_default().as_secs()
            ),
        ),
    };
    engine
        .log(
            level,
            "melodium".to_string(),
            format!("{reason}, ending within {} seconds", grace.as_secs()),
        )
        .await;
    engine.end().await;

    let ending = |stopped| match (signal, stopped) {
        (Some(signal), false) => Ending::Interrupted(Interruption::Ended(signal)),
        (Some(signal), true) => Ending::Interrupted(Interruption::Stopped(signal)),
        (None, stopped) => Ending::Expired { stopped },
    };
    let reason = {
        let grace_end = smol::Timer::after(grace).fuse();
        let next = next_interruption(interruptions).fuse();
        pin_mut!(grace_end, next);
        select! {
            _ = live => return Some(ending(false)),
            _ = grace_end => "still running at the end of the grace period".to_string(),
            next = next => match signal {
                Some(_) => format!("interrupted again by {}", signal_name(next)),
                None => format!("interrupted by {}", signal_name(next)),
            },
        }
    };
    engine
        .log(
            Level::Error,
            "melodium".to_string(),
            format!("{reason}, stopping"),
        )
        .await;

    // Tracks are dropped at their next await point; one computing without awaiting
    // is left behind after `STOP_TIMEOUT`.
    engine.stop().await;
    smol::future::or(live, async {
        smol::Timer::after(STOP_TIMEOUT).await;
    })
    .await;
    Some(ending(true))
}

/// Time given to stopped tracks and continuous tasks to be dropped.
#[cfg(any(unix, windows))]
const STOP_TIMEOUT: Duration = Duration::from_secs(2);

#[cfg(unix)]
struct Interruptions {
    signals: async_signal::Signals,
    /// Which listening of this process it is, the last one being the one that counts.
    rank: usize,
}

/// Number of times signals were listened to.
#[cfg(unix)]
static LISTENINGS: AtomicUsize = AtomicUsize::new(0);

#[cfg(unix)]
impl Interruptions {
    fn listen() -> Option<Self> {
        use async_signal::{Signal, Signals};

        let signals = Signals::new([Signal::Int, Signal::Term, Signal::Hup]).ok()?;
        let rank = LISTENINGS.fetch_add(1, Ordering::SeqCst) + 1;
        Some(Self { signals, rank })
    }

    async fn next(&mut self) -> Option<i32> {
        use futures::StreamExt;
        while let Some(signal) = self.signals.next().await {
            if let Ok(signal) = signal {
                return Some(signal as i32);
            }
        }
        None
    }

    fn grace(_signal: i32, grace: Duration) -> Duration {
        grace
    }

    /// Makes signals exit the process from now on, or exits it if it already got `signal`, in
    /// both cases after `FLUSH_TIMEOUT`, unless it exits by itself before.
    ///
    /// Dropping the signals would make the process ignore them: unregistering a signal does not
    /// bring its default action back. That action would also leave no time to write logs out.
    ///
    /// This runs in a thread of its own, as what keeps the process from exiting may hold the
    /// ones running tasks.
    fn close(mut self, signal: Option<i32>) {
        let exit = async move {
            let signal = match signal {
                Some(signal) => signal,
                None => match self.next().await {
                    Some(signal) => signal,
                    None => return,
                },
            };
            // A bit longer, as the process may be about to exit after the same time.
            smol::Timer::after(FLUSH_TIMEOUT + Duration::from_millis(500)).await;
            // Another engine living since then handles its interruptions by itself.
            if LISTENINGS.load(Ordering::SeqCst) == self.rank {
                melodium_common::executive::wipe_all();
                std::process::exit(Interruption::Stopped(signal).exit_code());
            }
        };
        let _ = std::thread::Builder::new()
            .name("interruption".to_string())
            .spawn(move || smol::block_on(exit));
    }
}

#[cfg(windows)]
struct Interruptions {
    events: async_channel::Receiver<i32>,
}

#[cfg(windows)]
impl Interruptions {
    fn listen() -> Option<Self> {
        console::listen().map(|events| Self { events })
    }

    async fn next(&mut self) -> Option<i32> {
        self.events.recv().await.ok()
    }

    fn grace(signal: i32, grace: Duration) -> Duration {
        if console::terminates(signal) {
            grace.min(console::TERMINATION_GRACE)
        } else {
            grace
        }
    }

    /// Stops listening: without handler left, Windows brings its default one back, which exits
    /// the process with `STATUS_CONTROL_C_EXIT`.
    fn close(self, _signal: Option<i32>) {
        console::close();
    }
}

#[cfg(windows)]
mod console {
    //! Console control events, received through `SetConsoleCtrlHandler`.

    use async_channel::{unbounded, Receiver, Sender};
    use core::time::Duration;
    use std::sync::Mutex;
    use windows_sys::core::BOOL;
    use windows_sys::Win32::System::Console::{
        SetConsoleCtrlHandler, CTRL_BREAK_EVENT, CTRL_CLOSE_EVENT, CTRL_C_EVENT, CTRL_LOGOFF_EVENT,
        CTRL_SHUTDOWN_EVENT,
    };

    /// Exit code of a process ended by Ctrl+C, as given by Windows.
    pub const STATUS_CONTROL_C_EXIT: i32 = 0xC000013Au32 as i32;

    /// Grace period once the console is closed, or on logoff or shutdown: Windows ends the
    /// process about five seconds after, logs and reports also need some of this time.
    pub const TERMINATION_GRACE: Duration = Duration::from_secs(2);

    static EVENTS: Mutex<Option<Sender<i32>>> = Mutex::new(None);

    /// Whether Windows ends the process once the handler of `event` returns.
    pub fn terminates(event: i32) -> bool {
        matches!(
            event as u32,
            CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT | CTRL_SHUTDOWN_EVENT
        )
    }

    pub fn event_name(event: i32) -> Option<&'static str> {
        match event as u32 {
            CTRL_C_EVENT => Some("Ctrl+C"),
            CTRL_BREAK_EVENT => Some("Ctrl+Break"),
            CTRL_CLOSE_EVENT => Some("console close"),
            CTRL_LOGOFF_EVENT => Some("logoff"),
            CTRL_SHUTDOWN_EVENT => Some("shutdown"),
            _ => None,
        }
    }

    unsafe extern "system" fn handler(event: u32) -> BOOL {
        let events = EVENTS.lock().ok().and_then(|events| events.clone());
        match events {
            Some(events) => {
                let _ = events.try_send(event as i32);
                if terminates(event as i32) {
                    // Windows ends the process as soon as this returns, so the handler
                    // waits for the process to exit by itself, or for Windows to end it.
                    loop {
                        std::thread::park();
                    }
                }
                1
            }
            None => 0,
        }
    }

    pub fn listen() -> Option<Receiver<i32>> {
        let (sender, receiver) = unbounded();
        *EVENTS.lock().ok()? = Some(sender);
        if unsafe { SetConsoleCtrlHandler(Some(handler), 1) } == 0 {
            close();
            return None;
        }
        Some(receiver)
    }

    pub fn close() {
        unsafe { SetConsoleCtrlHandler(Some(handler), 0) };
        if let Ok(mut events) = EVENTS.lock() {
            *events = None;
        }
    }
}
