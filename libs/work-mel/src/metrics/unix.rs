//! Measures shared by Unix systems.

use std::path::Path;

/// Bytes used on the file system holding `path`.
pub(super) fn disk_used(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = core::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: `path` is a C string, and `stats` is written when the call succeeds.
    let stats = unsafe {
        if libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) != 0 {
            return None;
        }
        stats.assume_init()
    };
    #[allow(clippy::useless_conversion)]
    let (blocks, free, size) = (
        u64::from(stats.f_blocks),
        u64::from(stats.f_bfree),
        u64::from(stats.f_frsize),
    );
    Some(blocks.saturating_sub(free).saturating_mul(size))
}
