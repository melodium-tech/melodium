//! Measures on macOS, always those of the whole host: there are no cgroups.

use super::sampler::{megabytes, Capacity, Counters, Cpu};
use core::mem::{size_of, MaybeUninit};
use std::time::Instant;

pub(super) use super::unix::disk_used;

/// Where usage is read.
pub(super) struct Probe {
    pub(super) cpus: u32,
    host: libc::mach_port_t,
}

/// Statistics of the host of a `flavor` whose answer is a `T`.
fn statistics<T>(host: libc::mach_port_t, flavor: libc::c_int) -> Option<T> {
    let mut statistics = MaybeUninit::<T>::zeroed();
    let mut count = (size_of::<T>() / size_of::<libc::integer_t>()) as libc::mach_msg_type_number_t;
    // SAFETY: `count` is the room of `statistics`, in integers, and `T` is a structure of
    // integers, valid when zeroed.
    unsafe {
        if libc::host_statistics64(host, flavor, statistics.as_mut_ptr().cast(), &mut count)
            != libc::KERN_SUCCESS
        {
            return None;
        }
        Some(statistics.assume_init())
    }
}

fn total_memory() -> Option<u64> {
    let mut memory: u64 = 0;
    let mut length = size_of::<u64>();
    // SAFETY: the name is a C string, and `length` is the room of `memory`.
    let result = unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&mut memory as *mut u64).cast(),
            &mut length,
            core::ptr::null_mut(),
            0,
        )
    };
    (result == 0).then_some(memory)
}

/// Bytes received and sent by the `en` interfaces (Ethernet and Wi-Fi), leaving out the
/// loopback, tunnels and bridges, whose traffic already goes through another one.
fn network() -> Option<(u64, u64)> {
    let mut name = [libc::CTL_NET, libc::PF_ROUTE, 0, 0, libc::NET_RT_IFLIST2, 0];
    let mut length = 0;
    // SAFETY: without buffer, only the length needed is written.
    if unsafe {
        libc::sysctl(
            name.as_mut_ptr(),
            name.len() as libc::c_uint,
            core::ptr::null_mut(),
            &mut length,
            core::ptr::null_mut(),
            0,
        )
    } != 0
    {
        return None;
    }
    let mut buffer = vec![0u8; length];
    // SAFETY: `length` is the room of `buffer`.
    if unsafe {
        libc::sysctl(
            name.as_mut_ptr(),
            name.len() as libc::c_uint,
            buffer.as_mut_ptr().cast(),
            &mut length,
            core::ptr::null_mut(),
            0,
        )
    } != 0
    {
        return None;
    }
    buffer.truncate(length);

    let (mut received, mut sent) = (0u64, 0u64);
    let mut rest = buffer.as_slice();
    // Each message starts with its length, on two bytes, then its version and its type.
    while rest.len() >= 4 {
        let size = usize::from(u16::from_ne_bytes([rest[0], rest[1]]));
        if size == 0 || size > rest.len() {
            break;
        }
        if i32::from(rest[3]) == libc::RTM_IFINFO2 && size >= size_of::<libc::if_msghdr2>() {
            // SAFETY: the message is long enough, and is read whatever its alignment.
            let message: libc::if_msghdr2 =
                unsafe { core::ptr::read_unaligned(rest.as_ptr().cast()) };
            let mut interface = [0u8; libc::IF_NAMESIZE];
            // SAFETY: `interface` has the room of any interface name.
            let named = unsafe {
                libc::if_indextoname(u32::from(message.ifm_index), interface.as_mut_ptr().cast())
            };
            if !named.is_null() && interface.starts_with(b"en") {
                received = received.saturating_add(message.ifm_data.ifi_ibytes);
                sent = sent.saturating_add(message.ifm_data.ifi_obytes);
            }
        }
        rest = &rest[size..];
    }
    Some((received, sent))
}

impl Probe {
    pub(super) fn new() -> Self {
        Self {
            cpus: std::thread::available_parallelism()
                .map(|cpus| cpus.get() as u32)
                .unwrap_or(1),
            // Taken once, each call giving a new right on the port.
            #[allow(deprecated)]
            // SAFETY: no argument.
            host: unsafe { libc::mach_host_self() },
        }
    }

    pub(super) fn scope(&self) -> &'static str {
        "host"
    }

    pub(super) fn capacity(&self) -> Capacity {
        Capacity {
            mcpu: Some(self.cpus * 1000),
            memory_mb: total_memory().map(megabytes),
        }
    }

    pub(super) fn counters(&self) -> Counters {
        let cpu = statistics::<libc::host_cpu_load_info>(self.host, libc::HOST_CPU_LOAD_INFO).map(
            |load| {
                let ticks = load.cpu_ticks.map(u64::from);
                let total: u64 = ticks.iter().sum();
                Cpu::Host {
                    busy: total.saturating_sub(ticks[libc::CPU_STATE_IDLE as usize]),
                    total,
                }
            },
        );
        Counters {
            at: Instant::now(),
            cpu,
            network: network(),
        }
    }

    /// Active, wired and compressed memory: what cannot be given away without being written
    /// somewhere, or is in use.
    pub(super) fn memory_used(&self) -> Option<u64> {
        let statistics = statistics::<libc::vm_statistics64>(self.host, libc::HOST_VM_INFO64)?;
        // SAFETY: no argument other than the name.
        let page = u64::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).ok()?;
        Some(
            (u64::from(statistics.active_count)
                + u64::from(statistics.wire_count)
                + u64::from(statistics.compressor_page_count))
            .saturating_mul(page),
        )
    }
}
