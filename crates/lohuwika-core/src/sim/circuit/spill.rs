// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Memory for samples that do not fit into the free RAM: pages of a temporary file. The
//! system writes them to the disk when it needs the RAM; readers see ordinary slices.

#![allow(unsafe_code)] // file mapping of the system

use std::ops::{Deref, DerefMut};

/// RAM that stays free for the system and other programs, in bytes.
const RESERVE: u64 = 1 << 30;

/// Values in RAM or in a temporary file.
pub(super) enum Buffer {
    Ram(Vec<f64>),
    File(FilePages),
}

impl Deref for Buffer {
    type Target = [f64];
    fn deref(&self) -> &[f64] {
        match self {
            Self::Ram(v) => v,
            Self::File(p) => p,
        }
    }
}

impl std::fmt::Debug for Buffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} values", self.len())
    }
}

impl Clone for Buffer {
    fn clone(&self) -> Self {
        Self::Ram(self.to_vec())
    }
}

impl Buffer {
    /// Append `row` if it still fits into the reserved size.
    pub(super) fn push(&mut self, row: &[f64]) -> bool {
        match self {
            Self::Ram(v) => {
                let fits = v.len() + row.len() <= v.capacity();
                if fits {
                    v.extend_from_slice(row);
                }
                fits
            }
            Self::File(p) => {
                let end = p.used + row.len();
                let fits = end <= p.values;
                if fits {
                    p.used = end;
                    let at = end - row.len();
                    p[at..].copy_from_slice(row);
                }
                fits
            }
        }
    }
}

/// Pages of a temporary file that vanishes with this value.
pub(super) struct FilePages {
    at: *mut f64,
    values: usize,
    used: usize,
    _file: std::fs::File,
}

// SAFETY: the pages belong to this value alone.
unsafe impl Send for FilePages {}
// SAFETY: shared access only reads.
unsafe impl Sync for FilePages {}

impl Deref for FilePages {
    type Target = [f64];
    fn deref(&self) -> &[f64] {
        // SAFETY: `values` numbers are mapped at `at` (page aligned, zero-filled), `used` is
        // never larger. No other process writes the file: Windows opens it without sharing,
        // Linux removes its name right after creating it.
        unsafe { std::slice::from_raw_parts(self.at, self.used) }
    }
}

impl DerefMut for FilePages {
    fn deref_mut(&mut self) -> &mut [f64] {
        // SAFETY: as above, and `self` is borrowed alone.
        unsafe { std::slice::from_raw_parts_mut(self.at, self.used) }
    }
}

impl FilePages {
    /// Space for `values` numbers on the disk, reserved at once. `None`: no space or not
    /// possible on this system.
    pub(super) fn new(values: usize) -> Option<Self> {
        let bytes = values.checked_mul(8).filter(|&b| b > 0)?;
        let (file, at) = os::map(bytes)?;
        Some(Self {
            at: at.cast(),
            values,
            used: 0,
            _file: file,
        })
    }
}

impl Drop for FilePages {
    fn drop(&mut self) {
        os::unmap(self.at.cast(), self.values * 8);
    }
}

/// Bytes the samples may still take in RAM. `None`: unknown.
pub(super) fn free_ram() -> Option<u64> {
    os::available().map(|free| free.saturating_sub(RESERVE))
}

#[cfg(any(windows, all(target_os = "linux", target_pointer_width = "64")))]
fn temporary_name() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let k = COUNT.fetch_add(1, Ordering::Relaxed);
    format!("lohuwika-{}-{k}.samples", std::process::id())
}

#[cfg(windows)]
mod os {
    use core::ffi::c_void;
    use std::fs::{File, OpenOptions};
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateFileMappingW(
            file: *mut c_void,
            security: *const c_void,
            protect: u32,
            high: u32,
            low: u32,
            name: *const u16,
        ) -> *mut c_void;
        fn MapViewOfFile(
            mapping: *mut c_void,
            access: u32,
            high: u32,
            low: u32,
            bytes: usize,
        ) -> *mut c_void;
        fn UnmapViewOfFile(at: *const c_void) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
    }
    const READ_WRITE: u32 = 4;
    const MAP_WRITE: u32 = 2;
    const TEMPORARY: u32 = 0x100;
    const DELETE_ON_CLOSE: u32 = 0x0400_0000;

    #[repr(C)]
    #[derive(Default)]
    struct MemoryStatus {
        length: u32,
        load: u32,
        total: u64,
        available: u64,
        rest: [u64; 5],
    }

    pub(super) fn map(bytes: usize) -> Option<(File, *mut c_void)> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            // No other process may open the file while its pages are borrowed as slices.
            .share_mode(0)
            .attributes(TEMPORARY)
            .custom_flags(DELETE_ON_CLOSE)
            .open(std::env::temp_dir().join(super::temporary_name()))
            .ok()?;
        file.set_len(bytes as u64).ok()?;
        // SAFETY: plain system calls with a valid file handle; results are checked. The view
        // keeps the mapping alive after its handle is closed.
        unsafe {
            let no_name = std::ptr::null();
            let mapping = CreateFileMappingW(
                file.as_raw_handle().cast(),
                std::ptr::null(),
                READ_WRITE,
                0,
                0,
                no_name,
            );
            if mapping.is_null() {
                return None;
            }
            let at = MapViewOfFile(mapping, MAP_WRITE, 0, 0, bytes);
            CloseHandle(mapping);
            (!at.is_null()).then_some((file, at))
        }
    }

    pub(super) fn unmap(at: *mut c_void, _bytes: usize) {
        // SAFETY: the view comes from `map` and is not used afterwards.
        unsafe { UnmapViewOfFile(at) };
    }

    pub(super) fn available() -> Option<u64> {
        let mut s = MemoryStatus {
            length: size_of::<MemoryStatus>() as u32,
            ..MemoryStatus::default()
        };
        // SAFETY: `s` has the size its first field says.
        (unsafe { GlobalMemoryStatusEx(&mut s) } != 0).then_some(s.available)
    }
}

#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
mod os {
    use core::ffi::{c_int, c_void};
    use std::fs::{File, OpenOptions};
    use std::os::fd::AsRawFd;
    use std::path::Path;

    extern "C" {
        fn mmap(
            at: *mut c_void,
            bytes: usize,
            protect: c_int,
            flags: c_int,
            file: c_int,
            offset: core::ffi::c_long,
        ) -> *mut c_void;
        fn munmap(at: *mut c_void, bytes: usize) -> c_int;
        fn posix_fallocate(
            file: c_int,
            offset: core::ffi::c_long,
            bytes: core::ffi::c_long,
        ) -> c_int;
    }
    const READ_WRITE: c_int = 3;
    const SHARED: c_int = 1;

    pub(super) fn map(bytes: usize) -> Option<(File, *mut c_void)> {
        // `/tmp` is often in RAM itself.
        let folder = match std::env::var_os("TMPDIR") {
            Some(d) => d.into(),
            None if Path::new("/var/tmp").is_dir() => "/var/tmp".into(),
            None => std::env::temp_dir(),
        };
        let path = folder.join(super::temporary_name());
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
            .ok()?;
        // The open file lives on without its name.
        std::fs::remove_file(&path).ok()?;
        // SAFETY: plain system calls with a valid file; results are checked. The space is
        // reserved, so that a full disk is an error here and no signal later.
        unsafe {
            if posix_fallocate(file.as_raw_fd(), 0, bytes.try_into().ok()?) != 0 {
                return None;
            }
            let at = mmap(
                std::ptr::null_mut(),
                bytes,
                READ_WRITE,
                SHARED,
                file.as_raw_fd(),
                0,
            );
            (at as isize != -1).then_some((file, at))
        }
    }

    pub(super) fn unmap(at: *mut c_void, bytes: usize) {
        // SAFETY: the pages come from `map` and are not used afterwards.
        unsafe { munmap(at, bytes) };
    }

    /// Free RAM of the machine, or of the control group (container) if that is less.
    pub(super) fn available() -> Option<u64> {
        let number = |text: &str, key: &str| -> Option<u64> {
            let line = text.lines().find(|l| l.starts_with(key))?;
            line.split_whitespace().nth(1)?.parse().ok()
        };
        let read = |p: &str| std::fs::read_to_string(p).ok();
        let machine = number(&read("/proc/meminfo")?, "MemAvailable:")? * 1024;
        let group = || -> Option<u64> {
            let limit: u64 = read("/sys/fs/cgroup/memory.max")?.trim().parse().ok()?;
            let used: u64 = read("/sys/fs/cgroup/memory.current")?.trim().parse().ok()?;
            // Pages of files can be dropped at any time.
            let files = number(&read("/sys/fs/cgroup/memory.stat")?, "file ").unwrap_or(0);
            Some(limit.saturating_sub(used.saturating_sub(files)))
        };
        Some(group().map_or(machine, |g| g.min(machine)))
    }
}

#[cfg(not(any(windows, all(target_os = "linux", target_pointer_width = "64"))))]
mod os {
    use core::ffi::c_void;
    pub(super) fn map(_bytes: usize) -> Option<(std::fs::File, *mut c_void)> {
        None
    }
    pub(super) fn unmap(_at: *mut c_void, _bytes: usize) {}
    pub(super) fn available() -> Option<u64> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(any(windows, all(target_os = "linux", target_pointer_width = "64")))]
    fn file_pages_keep_rows_and_refuse_more_than_their_size() {
        let mut b = Buffer::File(FilePages::new(6).expect("temporary file"));
        assert!(b.is_empty());
        assert!(b.push(&[1.0, 2.0, 3.0]));
        assert!(b.push(&[4.0, 5.0, f64::MIN_POSITIVE]));
        assert!(!b.push(&[7.0, 8.0, 9.0]), "full");
        assert_eq!(&b[..], [1.0, 2.0, 3.0, 4.0, 5.0, f64::MIN_POSITIVE]);
        assert_eq!(&b.clone()[..], &b[..]);
    }

    #[test]
    fn impossible_sizes_give_no_pages() {
        assert!(FilePages::new(0).is_none());
        assert!(FilePages::new(usize::MAX).is_none());
        // More than any disk.
        assert!(FilePages::new(1 << 57).is_none());
    }

    #[test]
    #[cfg(any(windows, all(target_os = "linux", target_pointer_width = "64")))]
    fn free_ram_is_known() {
        assert!(os::available().is_some_and(|b| b > 1 << 20));
    }
}
