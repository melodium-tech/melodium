//! Measures on Windows, those of what the system shows the engine, the whole host outside
//! containers.

use super::sampler::{megabytes, Capacity, Counters, Cpu};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::time::Instant;
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetSystemTimes;

/// Flag of the interfaces backed by an adapter.
const HARDWARE_INTERFACE: u8 = 1;

/// Where usage is read.
pub(super) struct Probe {
    pub(super) cpus: u32,
}

/// Bytes used on the file system holding `path`.
pub(super) fn disk_used(path: &Path) -> Option<u64> {
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let (mut total, mut free) = (0u64, 0u64);
    // SAFETY: `path` ends with a null, and the other pointers are to `u64` or null.
    let done =
        unsafe { GetDiskFreeSpaceExW(path.as_ptr(), core::ptr::null_mut(), &mut total, &mut free) };
    (done != 0).then(|| total.saturating_sub(free))
}

fn memory() -> Option<MEMORYSTATUSEX> {
    // SAFETY: a structure of integers, valid when zeroed.
    let mut status: MEMORYSTATUSEX = unsafe { core::mem::zeroed() };
    status.dwLength = core::mem::size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: `status` gives its length.
    (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status)
}

fn cpu() -> Option<Cpu> {
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut idle, mut kernel, mut user) = (zero, zero, zero);
    // SAFETY: the three pointers are to `FILETIME`.
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return None;
    }
    let ticks =
        |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    // The kernel time includes the idle one.
    let total = ticks(kernel).saturating_add(ticks(user));
    Some(Cpu::Host {
        busy: total.saturating_sub(ticks(idle)),
        total,
    })
}

/// Bytes received and sent by the hardware interfaces: the others (loopback, filters, virtual
/// switches and tunnels) repeat their traffic. None when there is no hardware interface.
fn network() -> Option<(u64, u64)> {
    let mut table: *mut MIB_IF_TABLE2 = core::ptr::null_mut();
    // SAFETY: `table` receives a table to free.
    if unsafe { GetIfTable2(&mut table) } != 0 || table.is_null() {
        return None;
    }
    // SAFETY: the table holds `NumEntries` rows from `Table`, and is freed once read.
    let bytes = unsafe {
        let rows = core::slice::from_raw_parts(
            core::ptr::addr_of!((*table).Table)
                .cast::<windows_sys::Win32::NetworkManagement::IpHelper::MIB_IF_ROW2>(),
            (*table).NumEntries as usize,
        );
        let bytes = rows
            .iter()
            .filter(|row| row.InterfaceAndOperStatusFlags._bitfield & HARDWARE_INTERFACE != 0)
            .fold(None, |sum, row| {
                let (received, sent): (u64, u64) = sum.unwrap_or_default();
                Some((
                    received.saturating_add(row.InOctets),
                    sent.saturating_add(row.OutOctets),
                ))
            });
        FreeMibTable(table.cast());
        bytes
    };
    bytes
}

impl Probe {
    pub(super) fn new() -> Self {
        Self {
            cpus: std::thread::available_parallelism()
                .map(|cpus| cpus.get() as u32)
                .unwrap_or(1),
        }
    }

    pub(super) fn scope(&self) -> &'static str {
        "host"
    }

    pub(super) fn capacity(&self) -> Capacity {
        Capacity {
            mcpu: Some(self.cpus * 1000),
            memory_mb: memory().map(|status| megabytes(status.ullTotalPhys)),
        }
    }

    pub(super) fn counters(&self) -> Counters {
        Counters {
            at: Instant::now(),
            cpu: cpu(),
            network: network(),
        }
    }

    pub(super) fn memory_used(&self) -> Option<u64> {
        memory().map(|status| status.ullTotalPhys.saturating_sub(status.ullAvailPhys))
    }
}
