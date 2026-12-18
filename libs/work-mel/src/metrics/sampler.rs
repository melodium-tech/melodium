//! Sampling and posting, the same on every system measured: each gives its `Probe`.

use super::platform::{disk_used, Probe};
use crate::http;
use async_channel::Receiver;
use core::future::Future;
use core::time::Duration;
use serde::Serialize;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::Instant;
use uuid::Uuid;

const SAMPLE_EVERY: Duration = Duration::from_secs(15);
const POST_EVERY: Duration = Duration::from_secs(60);
/// Longest a post is waited for, and the last one, which delays the end of the run.
const POST_TIMEOUT: Duration = Duration::from_secs(10);
const LAST_POST_TIMEOUT: Duration = Duration::from_secs(5);
/// Most samples a post carries, and so most kept while they cannot be posted.
const MAX_SAMPLES: usize = 100;
/// Refusals in a row after which nothing more is sent.
const MAX_REFUSALS: u32 = 3;
const MIB: u64 = 1 << 20;

#[derive(Debug, Serialize)]
struct Report<'a> {
    run_id: Uuid,
    group_id: Uuid,
    scope: &'a str,
    capacity: &'a Capacity,
    samples: Vec<&'a Sample>,
}

#[derive(Debug, Default, Serialize)]
pub(super) struct Capacity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) mcpu: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) memory_mb: Option<u32>,
}

#[derive(Debug, Default, Serialize)]
struct Sample {
    date: String,
    /// Over the interval since the previous sample.
    #[serde(skip_serializing_if = "Option::is_none")]
    cpu_mcpu: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    memory_mb: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disk_used_mb: Option<u32>,
    /// Since the previous sample.
    #[serde(skip_serializing_if = "Option::is_none")]
    net_rx_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    net_tx_bytes: Option<u64>,
}

/// CPU time spent since an origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cpu {
    /// Microseconds of CPU used by the cgroup, on Linux.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Cgroup(u64),
    /// Busy and total time of all the CPUs of the host, in any unit.
    Host { busy: u64, total: u64 },
}

/// Values which only grow, a sample being made of what they grew by.
pub(super) struct Counters {
    pub(super) at: Instant,
    pub(super) cpu: Option<Cpu>,
    /// Bytes received and sent.
    pub(super) network: Option<(u64, u64)>,
}

pub(super) fn megabytes(bytes: u64) -> u32 {
    u32::try_from(bytes / MIB).unwrap_or(u32::MAX)
}

/// Path whose file system gives the disk usage: the directory of the first volume of the
/// worker, or else the current directory of the engine.
///
/// The figure is the used space of that whole file system, not of the volume: it includes
/// anything else stored there, and other volumes are only counted when they share it.
fn disk_path() -> PathBuf {
    std::env::var("MELODIUM_RUN_VOLUMES")
        .ok()
        .and_then(|volumes| {
            let volume = volumes.split(',').find(|name| !name.is_empty())?;
            std::env::var_os(format!("MELODIUM_RUN_VOLUME_{volume}"))
        })
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// A sample of what happened between `previous` and `current`.
fn sample(probe: &Probe, disk: &Path, previous: &Counters, current: &Counters) -> Sample {
    let network = previous.network.zip(current.network);
    Sample {
        date: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        cpu_mcpu: previous.cpu.zip(current.cpu).and_then(|(from, to)| {
            mcpu(from, to, current.at.duration_since(previous.at), probe.cpus)
        }),
        memory_mb: probe.memory_used().map(megabytes),
        disk_used_mb: disk_used(disk).map(megabytes),
        net_rx_bytes: network.map(|((from, _), (to, _))| to.saturating_sub(from)),
        net_tx_bytes: network.map(|((_, from), (_, to))| to.saturating_sub(from)),
    }
}

/// CPU used between two readings, in mCPU.
fn mcpu(from: Cpu, to: Cpu, elapsed: Duration, cpus: u32) -> Option<u32> {
    let value = match (from, to) {
        (Cpu::Cgroup(from), Cpu::Cgroup(to)) => {
            (to.saturating_sub(from) as u128 * 1000).checked_div(elapsed.as_micros())?
        }
        (
            Cpu::Host {
                busy: from_busy,
                total: from_total,
            },
            Cpu::Host { busy, total },
        ) => (busy.saturating_sub(from_busy) as u128 * cpus as u128 * 1000)
            .checked_div(total.saturating_sub(from_total) as u128)?,
        _ => return None,
    };
    u32::try_from(value).ok()
}

/// What became of a post.
#[derive(Debug, PartialEq)]
enum Posted {
    Accepted,
    /// Worth sending again with the next one.
    Later(String),
    /// Never accepted.
    Refused(String),
}

fn posted(status: u16, reason: String) -> Posted {
    match status {
        200 => Posted::Accepted,
        429 => Posted::Later(reason),
        400..=499 => Posted::Refused(reason),
        _ => Posted::Later(reason),
    }
}

/// Run the samples are reported for.
struct Run<'a> {
    run_id: Uuid,
    group_id: Uuid,
    scope: &'a str,
    capacity: Capacity,
}

/// Samples every `sample_every` until `stopped`, posting them every `post_every` and once
/// stopped.
async fn sample_and_post<S, P, F>(
    run: Run<'_>,
    sample_every: Duration,
    post_every: Duration,
    stopped: Receiver<()>,
    mut sample: S,
    mut post: P,
) where
    S: FnMut() -> Sample,
    P: FnMut(String) -> F,
    F: Future<Output = Posted>,
{
    let mut pending: VecDeque<Sample> = VecDeque::new();
    let mut next_sample = Instant::now() + sample_every;
    let mut next_post = Instant::now() + post_every;
    let mut refusals = 0;
    let mut told = false;
    loop {
        let last = smol::future::or(
            async {
                // A sender dropped stops too.
                let _ = stopped.recv().await;
                true
            },
            async {
                smol::Timer::at(next_sample).await;
                false
            },
        )
        .await;
        next_sample += sample_every;
        pending.push_back(sample());
        while pending.len() > MAX_SAMPLES {
            pending.pop_front();
        }

        if last || Instant::now() >= next_post {
            next_post = Instant::now() + post_every;
            let body = serde_json::to_string(&Report {
                run_id: run.run_id,
                group_id: run.group_id,
                scope: run.scope,
                capacity: &run.capacity,
                samples: pending.iter().collect(),
            })
            .unwrap_or_default();
            let timeout = if last {
                LAST_POST_TIMEOUT
            } else {
                POST_TIMEOUT
            };
            let outcome = smol::future::or(post(body), async {
                smol::Timer::after(timeout).await;
                Posted::Later("no answer".to_string())
            })
            .await;
            let failure = match outcome {
                Posted::Accepted => {
                    pending.clear();
                    refusals = 0;
                    None
                }
                Posted::Later(reason) => Some(reason),
                Posted::Refused(reason) => {
                    pending.clear();
                    refusals += 1;
                    Some(reason)
                }
            };
            if let Some(reason) = failure.filter(|_| !told) {
                told = true;
                eprintln!("Failed to report usage: {reason}");
            }
        }
        if last || refusals >= MAX_REFUSALS {
            break;
        }
    }
}

/// Reports the usage of the run of this engine until `stopped`.
pub(super) async fn report(stopped: Receiver<()>) {
    let probe = Probe::new();
    let disk = disk_path();
    let url = format!(
        "{}/execution/report/run/{}/metrics",
        crate::API_URL.as_str(),
        melodium_engine::execution_run_id()
    );
    let run = Run {
        run_id: *melodium_engine::execution_run_id(),
        group_id: *melodium_engine::execution_group_id(),
        scope: probe.scope(),
        capacity: probe.capacity(),
    };
    let authorization = crate::reporting::authorization();
    let mut previous = probe.counters();
    sample_and_post(
        run,
        SAMPLE_EVERY,
        POST_EVERY,
        stopped,
        || {
            let current = probe.counters();
            let sample = sample(&probe, &disk, &previous, &current);
            previous = current;
            sample
        },
        |body| {
            let (url, authorization) = (&url, &authorization);
            async move {
                match http::post(url, authorization, body).await {
                    Ok(response) => posted(response.status, response.error()),
                    Err(error) => Posted::Later(error),
                }
            }
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn cpu_is_given_in_mcpu_over_the_interval() {
        assert_eq!(
            mcpu(
                Cpu::Cgroup(1_000_000),
                Cpu::Cgroup(8_500_000),
                Duration::from_secs(15),
                4
            ),
            Some(500)
        );
        let host = |busy, total| Cpu::Host { busy, total };
        assert_eq!(
            mcpu(host(100, 1000), host(350, 2000), Duration::from_secs(15), 4),
            Some(1000)
        );
        assert_eq!(
            mcpu(host(1, 1), host(1, 1), Duration::from_secs(1), 4),
            None
        );
        assert_eq!(
            mcpu(Cpu::Cgroup(0), host(1, 1), Duration::from_secs(1), 4),
            None
        );
    }

    #[test]
    fn this_machine_is_measured() {
        let probe = Probe::new();
        let previous = probe.counters();
        std::thread::sleep(Duration::from_millis(200));
        let sample = sample(&probe, &disk_path(), &previous, &probe.counters());
        assert!(sample.cpu_mcpu.is_some(), "{sample:?}");
        assert!(sample.memory_mb.is_some_and(|mb| mb > 0), "{sample:?}");
        assert!(sample.disk_used_mb.is_some(), "{sample:?}");
        // Windows only counts hardware interfaces, which not every machine shows.
        assert!(cfg!(windows) || sample.net_rx_bytes.is_some(), "{sample:?}");
        assert!(probe.capacity().memory_mb.is_some());
        assert!(probe.capacity().mcpu.is_some());
    }

    /// Runs the loop until it ends by itself or after `for_`, answering with `answers`, then
    /// `Accepted`, and gives the number of samples of each post.
    fn posts(answers: Vec<Posted>, for_: Duration) -> Vec<usize> {
        let answers = RefCell::new(VecDeque::from(answers));
        let posts = RefCell::new(Vec::new());
        let (stop, stopped) = async_channel::bounded(1);
        let run = Run {
            run_id: Uuid::nil(),
            group_id: Uuid::nil(),
            scope: "host",
            capacity: Capacity::default(),
        };
        let _stopping = smol::spawn(async move {
            smol::Timer::after(for_).await;
            let _ = stop.send(()).await;
        });
        smol::block_on(sample_and_post(
            run,
            Duration::from_millis(20),
            Duration::ZERO,
            stopped,
            Sample::default,
            |body| {
                let report: serde_json::Value = serde_json::from_str(&body).unwrap();
                posts
                    .borrow_mut()
                    .push(report["samples"].as_array().unwrap().len());
                let answer = answers.borrow_mut().pop_front().unwrap_or(Posted::Accepted);
                async move { answer }
            },
        ));
        posts.into_inner()
    }

    #[test]
    fn a_stop_posts_a_last_sample() {
        assert_eq!(posts(vec![], Duration::ZERO), [1]);
    }

    #[test]
    fn samples_not_taken_yet_are_sent_again() {
        let later = || Posted::Later("busy".to_string());
        let sent = posts(vec![later(), later()], Duration::from_millis(90));
        assert_eq!(&sent[..3], [1, 2, 3], "{sent:?}");
        assert_eq!(sent[3], 1, "{sent:?}");
    }

    #[test]
    fn nothing_more_is_sent_after_refusals_in_a_row() {
        let refused = || Posted::Refused("no".to_string());
        assert_eq!(
            posts(
                vec![refused(), refused(), refused(), refused()],
                Duration::from_secs(5)
            ),
            [1, 1, 1]
        );
    }

    #[test]
    fn only_a_429_refusal_is_sent_again() {
        assert_eq!(posted(200, String::new()), Posted::Accepted);
        assert!(matches!(posted(429, String::new()), Posted::Later(_)));
        assert!(matches!(posted(503, String::new()), Posted::Later(_)));
        assert!(matches!(posted(400, String::new()), Posted::Refused(_)));
        assert!(matches!(posted(403, String::new()), Posted::Refused(_)));
    }
}
