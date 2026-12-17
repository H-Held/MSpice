// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Cores this process may use (`--threads auto`, LoHuWiKa#161 R2). Taken from the reference
//! branch of 162 (Lucas).
#![allow(unsafe_code)] // Windows: affinity and job limit of the process, see `allowed_cores`

/// Cores this process may use. `available_parallelism` knows CPU sets and quotas on Linux, but
/// ignores the affinity of the process and the CPU limit of its job object on Windows.
pub(crate) fn allowed_cores() -> usize {
    let all = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let own = affinity().map_or(all, |n| n.min(all));
    cpu_rate().map_or(own, |r| own.min(share(all, r))).max(1)
}

/// Whole cores that `rate` (hundredths of a percent of all cores) pays for, rounded up.
fn share(cores: usize, rate: u32) -> usize {
    (cores * rate as usize).div_ceil(10_000)
}

/// Hard CPU limit of the job object, in hundredths of a percent of all cores.
#[cfg(windows)]
fn cpu_rate() -> Option<u32> {
    const CPU_RATE_CONTROL: i32 = 15;
    const ENABLED_HARD_CAP: u32 = 0x1 | 0x4;
    #[link(name = "kernel32")]
    extern "system" {
        fn QueryInformationJobObject(
            job: *mut core::ffi::c_void,
            class: i32,
            info: *mut [u32; 2],
            bytes: u32,
            written: *mut u32,
        ) -> i32;
    }
    // Flags, rate.
    let mut info = [0_u32; 2];
    // SAFETY: `info` has the 8 bytes of JOBOBJECT_CPU_RATE_CONTROL_INFORMATION; a null job is
    // the one of this process (call fails without a job), a null `written` is allowed.
    let ok = unsafe {
        QueryInformationJobObject(
            std::ptr::null_mut(),
            CPU_RATE_CONTROL,
            &mut info,
            8,
            std::ptr::null_mut(),
        )
    };
    (ok != 0 && info[0] & ENABLED_HARD_CAP == ENABLED_HARD_CAP && info[1] > 0).then_some(info[1])
}

#[cfg(not(windows))]
fn cpu_rate() -> Option<u32> {
    None
}

#[cfg(windows)]
fn affinity() -> Option<usize> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn GetProcessAffinityMask(
            process: *mut core::ffi::c_void,
            own: *mut usize,
            system: *mut usize,
        ) -> i32;
    }
    let (mut own, mut system) = (0, 0);
    // SAFETY: both pointers are valid for writes; the pseudo handle needs no closing.
    let ok = unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut own, &mut system) };
    // 0: the process runs in several processor groups.
    (ok != 0 && own != 0).then_some(own.count_ones() as usize)
}

#[cfg(not(windows))]
fn affinity() -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cpu_limit_counts_as_whole_cores() {
        assert_eq!(share(12, 10_000), 12);
        assert_eq!(share(12, 5_000), 6);
        // 1 % of 12 cores still needs one.
        assert_eq!(share(12, 100), 1);
    }

    #[test]
    fn at_least_one_core_and_never_more_than_std() {
        let all = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
        assert!((1..=all).contains(&allowed_cores()));
    }
}
