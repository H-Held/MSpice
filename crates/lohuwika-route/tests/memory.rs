// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#107 C10 and C17: memory of the dense board. Own test binary: the peak resident
//! memory (Linux `VmHWM`) is per process, other tests must not run beside it.

mod common;

use common::{route, Dir};
use lohuwika_route::{check_peak, Options};

const GIB: u64 = 1 << 30;

/// Fast class: under 2 s each (release, median of 3, LoHuWiKa#107 SUMMARY.md).
mod larger_boards {
    use super::*;

    #[test]
    fn c10_dense_board_stays_below_one_gib() {
        let d = Dir::new("c10");
        let board = d.copy("dense.kicad_pcb");
        let mut o = Options::new(&board);
        o.threads = 8;
        let r = route(&o).expect("route");
        let grid = r.json["grid_bytes"].as_u64().expect("grid_bytes");
        assert_eq!(check_peak(grid, GIB), Ok(()));
        // Measured peak where the system reports it (Linux `VmHWM`); the grid count everywhere.
        #[cfg(target_os = "linux")]
        {
            let peak = r.json["peak_rss_bytes"]
                .as_u64()
                .expect("Linux reports VmHWM");
            assert_eq!(check_peak(peak, GIB), Ok(()));
        }
    }
}

#[test]
fn c17_a_limit_of_one_mib_fails_with_the_measured_peak() {
    let peak = lohuwika_route::peak_rss_bytes().unwrap_or(5 << 20);
    let e = check_peak(peak, 1 << 20).expect_err("a test process needs more than 1 MiB");
    assert_eq!(
        e,
        format!("peak memory {peak} bytes is not below the limit of 1048576 bytes")
    );
}
