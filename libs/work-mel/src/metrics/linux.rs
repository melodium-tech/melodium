//! Measures on Linux: the cgroup of the engine when it has its own, else the host.

use super::sampler::{megabytes, Capacity, Counters, Cpu};
use std::path::Path;
use std::time::Instant;

pub(super) use super::unix::disk_used;

const CGROUP: &str = "/sys/fs/cgroup";

/// Where usage is read.
pub(super) struct Probe {
    cgroup: bool,
    pub(super) cpus: u32,
}

fn read(path: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Value of the line `key value` of a cgroup statistics file.
fn parse_stat(content: &str, key: &str) -> Option<u64> {
    content.lines().find_map(|line| {
        let (name, value) = line.split_once(' ')?;
        (name == key).then(|| value.trim().parse().ok()).flatten()
    })
}

/// CPUs allowed by a `cpu.max`, in mCPU, none without limit.
fn parse_cpu_max(content: &str) -> Option<u32> {
    let mut parts = content.split_whitespace();
    let quota: u64 = parts.next()?.parse().ok()?;
    let period: u64 = parts.next()?.parse().ok()?;
    u32::try_from(quota.saturating_mul(1000).checked_div(period)?).ok()
}

/// Busy and total ticks of the first line of `/proc/stat`.
fn parse_proc_stat(content: &str) -> Option<(u64, u64)> {
    let ticks: Vec<u64> = content
        .lines()
        .find_map(|line| line.strip_prefix("cpu "))?
        .split_whitespace()
        // user nice system idle iowait irq softirq steal, guests being part of user and nice.
        .take(8)
        .map(|value| value.parse().ok())
        .collect::<Option<_>>()?;
    let total: u64 = ticks.iter().sum();
    let idle = ticks.get(3)? + ticks.get(4).copied().unwrap_or(0);
    Some((total.saturating_sub(idle), total))
}

/// Value of the line `key: value kB` of `/proc/meminfo`, in bytes.
fn parse_meminfo(content: &str, key: &str) -> Option<u64> {
    content.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name != key {
            return None;
        }
        let kib: u64 = value.split_whitespace().next()?.parse().ok()?;
        Some(kib * 1024)
    })
}

/// Bytes received and sent by the interfaces of `/proc/net/dev`, leaving out the loopback and
/// those of containers, whose traffic already goes through another one.
fn parse_net_dev(content: &str) -> (u64, u64) {
    const INTERNAL: [&str; 8] = [
        "veth", "docker", "br-", "virbr", "cni", "flannel", "cali", "podman",
    ];
    content
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| {
            let name = name.trim();
            name != "lo" && !INTERNAL.iter().any(|prefix| name.starts_with(prefix))
        })
        .filter_map(|(_, values)| {
            let values: Vec<&str> = values.split_whitespace().collect();
            Some((
                values.first()?.parse::<u64>().ok()?,
                values.get(8)?.parse::<u64>().ok()?,
            ))
        })
        .fold((0, 0), |(rx, tx), (r, t)| (rx + r, tx + t))
}

impl Probe {
    pub(super) fn new() -> Self {
        Self {
            // The root cgroup of a host has no memory of its own: the file only exists for an
            // engine whose cgroup is the root it sees, as in containers.
            cgroup: Path::new(CGROUP).join("memory.current").exists(),
            cpus: std::thread::available_parallelism()
                .map(|cpus| cpus.get() as u32)
                .unwrap_or(1),
        }
    }

    pub(super) fn scope(&self) -> &'static str {
        if self.cgroup {
            "cgroup"
        } else {
            "host"
        }
    }

    pub(super) fn capacity(&self) -> Capacity {
        let host_memory =
            read("/proc/meminfo").and_then(|content| parse_meminfo(&content, "MemTotal"));
        let (mcpu, memory) = if self.cgroup {
            (
                read(format!("{CGROUP}/cpu.max")).and_then(|content| parse_cpu_max(&content)),
                read(format!("{CGROUP}/memory.max"))
                    .and_then(|content| content.trim().parse().ok()),
            )
        } else {
            (None, None)
        };
        Capacity {
            mcpu: mcpu.or(Some(self.cpus * 1000)),
            memory_mb: memory.or(host_memory).map(megabytes),
        }
    }

    pub(super) fn counters(&self) -> Counters {
        Counters {
            at: Instant::now(),
            cpu: if self.cgroup {
                read(format!("{CGROUP}/cpu.stat"))
                    .and_then(|content| parse_stat(&content, "usage_usec"))
                    .map(Cpu::Cgroup)
            } else {
                read("/proc/stat")
                    .and_then(|content| parse_proc_stat(&content))
                    .map(|(busy, total)| Cpu::Host { busy, total })
            },
            network: read("/proc/net/dev").map(|content| parse_net_dev(&content)),
        }
    }

    pub(super) fn memory_used(&self) -> Option<u64> {
        if self.cgroup {
            read(format!("{CGROUP}/memory.current")).and_then(|content| content.trim().parse().ok())
        } else {
            let content = read("/proc/meminfo")?;
            Some(
                parse_meminfo(&content, "MemTotal")?
                    .saturating_sub(parse_meminfo(&content, "MemAvailable")?),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cgroup_files_are_read() {
        let stat =
            "usage_usec 19325376794\nuser_usec 16209064312\nsystem_usec 3116312481\nnr_periods 0\n";
        assert_eq!(parse_stat(stat, "usage_usec"), Some(19_325_376_794));
        assert_eq!(parse_stat(stat, "usage"), None);
        assert_eq!(parse_cpu_max("max 100000\n"), None);
        assert_eq!(parse_cpu_max("50000 100000\n"), Some(500));
        assert_eq!(parse_cpu_max("200000 100000\n"), Some(2000));
    }

    #[test]
    fn proc_files_are_read() {
        let stat = "cpu  1645002 15 419192 30768028 2392689 0 11563 0 0 0\ncpu0 100340 1 23594 1962183 111853 0 463 0 0 0\n";
        assert_eq!(parse_proc_stat(stat), Some((2_075_772, 35_236_489)));
        let meminfo = "MemTotal:       16072020 kB\nMemFree:          396260 kB\nMemAvailable:    2857868 kB\n";
        assert_eq!(parse_meminfo(meminfo, "MemTotal"), Some(16_072_020 * 1024));
        assert_eq!(parse_meminfo(meminfo, "Buffers"), None);
        let net = "Inter-|   Receive                |  Transmit\n face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed\n    lo: 2029385329  551696    0    0    0     0          0         0 2029385329  551696    0    0    0     0       0          0\nenp7s0f1:       5       0    0    0    0     0          0         0        7       0    0    0    0     0       0          0\nwlp8s0: 600339143  671560    0  947    0     0          0         0 127379186  347752    0    0    0     0       0          0\ndocker0: 1000 1 0 0 0 0 0 0 1000 1 0 0 0 0 0 0\n";
        assert_eq!(parse_net_dev(net), (600_339_148, 127_379_193));
    }
}
