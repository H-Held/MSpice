// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#107 C16: the determinism check of C9 must detect a changed commit order. Own test
//! binary, because the hook is a process-wide switch.

mod common;

use std::fs;
use std::sync::atomic::Ordering;

use common::{route, Dir};
use lohuwika_route::router::SHUFFLE_COMMITS;
use lohuwika_route::Options;

/// Fast class: under 2 s each (release, median of 3, LoHuWiKa#107 SUMMARY.md).
mod larger_boards {
    use super::*;

    #[test]
    fn c16_changed_commit_order_changes_the_output() {
        let d = Dir::new("c16");
        let board = d.copy("dense.kicad_pcb");
        let mut o = Options::new(&board);
        o.out = Some(d.path().join("a.kicad_pcb"));
        route(&o).expect("route");
        SHUFFLE_COMMITS.store(true, Ordering::SeqCst);
        o.out = Some(d.path().join("b.kicad_pcb"));
        let r = route(&o);
        SHUFFLE_COMMITS.store(false, Ordering::SeqCst);
        r.expect("route");
        let (a, b) = (
            fs::read(d.path().join("a.kicad_pcb")).expect("a"),
            fs::read(d.path().join("b.kicad_pcb")).expect("b"),
        );
        assert!(
            a != b,
            "the determinism test would not see a changed commit order"
        );
    }
}
