//! Usage of the machine or cgroup the engine runs in, sampled and reported to api.melodium.tech
//! for runs reporting to it.
//!
//! Linux, macOS and Windows are measured, nothing being reported elsewhere. Reporting is
//! best effort: it never fails nor slows a run.
//!
//! What the samples cover:
//! - Linux: the cgroup (v2) of the engine when it has its own, such as in a pod, else the host.
//! - macOS: the host. Memory used is the active, wired and compressed one, and network the
//!   traffic of the `en` interfaces (Ethernet and Wi-Fi).
//! - Windows: the host, as the system shows it to the engine: the limits of a container are not
//!   read. Network is the traffic of the hardware interfaces, none being reported without any,
//!   which is to be expected in a container.
//!
//! The disk usage is the used space of the file system holding the first volume of the worker
//! (the first name in `MELODIUM_RUN_VOLUMES`), or holding the current directory of the engine
//! without volumes. It therefore:
//! - includes anything else stored on that file system, such as the rest of the host's disk
//!   for a volume that is a local directory;
//! - leaves out other volumes on other file systems, and everything written outside this one.

use core::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(true);

/// Sets whether usage is sampled and reported along with runs, as it is by default.
pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

/// Usage sampled until stopped, or dropped.
#[cfg(all(
    feature = "real",
    any(target_os = "linux", target_os = "macos", windows)
))]
pub struct UsageSampler {
    stop: async_channel::Sender<()>,
    task: smol::Task<()>,
}

#[cfg(not(all(
    feature = "real",
    any(target_os = "linux", target_os = "macos", windows)
)))]
pub struct UsageSampler;

impl UsageSampler {
    /// Takes a last sample, reports what is not yet, and stops.
    pub async fn stop(self) {
        #[cfg(all(
            feature = "real",
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        {
            let _ = self.stop.try_send(());
            self.task.await;
        }
    }
}

/// Starts sampling the usage of the run of this engine, none where it cannot be measured or
/// when disabled.
pub fn start() -> Option<UsageSampler> {
    #[cfg(all(
        feature = "real",
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    if ENABLED.load(Ordering::Relaxed) {
        let (stop, stopped) = async_channel::bounded(1);
        let task = smol::spawn(sampler::report(stopped));
        return Some(UsageSampler { stop, task });
    }
    None
}

#[cfg(all(
    feature = "real",
    any(target_os = "linux", target_os = "macos", windows)
))]
mod sampler;

#[cfg(all(feature = "real", any(target_os = "linux", target_os = "macos")))]
mod unix;

#[cfg(all(feature = "real", target_os = "linux"))]
#[path = "metrics/linux.rs"]
mod platform;

#[cfg(all(feature = "real", target_os = "macos"))]
#[path = "metrics/macos.rs"]
mod platform;

#[cfg(all(feature = "real", windows))]
#[path = "metrics/windows.rs"]
mod platform;
