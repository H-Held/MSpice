// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#126: a worker panic reaches the caller; before, the worker's nets counted as routed
//! (exit 0, no copper). Own test binary, because the hook is a process-wide switch.

mod common;

use std::sync::atomic::Ordering;

use common::{route, Dir};
use lohuwika_route::router::PANIC_WORKER;
use lohuwika_route::Options;

#[test]
fn worker_panic_stops_the_run() {
    let d = Dir::new("126-panic");
    let board = d.copy("small.kicad_pcb");
    let mut o = Options::new(&board);
    o.threads = 2;
    PANIC_WORKER.store(true, Ordering::SeqCst);
    let r = std::panic::catch_unwind(|| route(&o));
    PANIC_WORKER.store(false, Ordering::SeqCst);
    let p = r.expect_err("the run must not return");
    assert_eq!(p.downcast_ref::<&str>(), Some(&"test hook: worker panic"));
    assert!(!d.path().join("small-routed.kicad_pcb").exists());
    // Positive: without the hook the same board routes completely.
    assert_eq!(route(&o).expect("route").exit, 0);
}
