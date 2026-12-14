// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#107 R6 acceptance with KiCad: `kicad-cli pcb drc` (KiCad 10) on the routed
//! reference boards gives 0 errors and 0 unconnected items.
//!
//! Needs `kicad-cli` (or env `KICAD_CLI`), which the CI images do not have: the tests are
//! ignored by default and run with `cargo test -p lohuwika-route --release --test kicad_drc --
//! --ignored`. The same boards pass the router's own check in `route.rs` on every CI run.

mod common;

use common::{kicad_drc, route, Dir, PLANES};
use lohuwika_route::Options;

fn routed(name: &str, planes: bool, tag: &str) -> (Dir, std::path::PathBuf) {
    let d = Dir::new(&format!("kicad-{tag}"));
    let board = d.copy(&format!("{name}.kicad_pcb"));
    if planes {
        d.write("lohuwika-layout.toml", PLANES);
    }
    let r = route(&Options::new(&board)).expect("route");
    assert_eq!(r.exit, 0, "{:?}", r.unrouted);
    (d, r.out)
}

/// Medium class: 2.3 to 31 s each (release, median of 3, KiCad 10.0.8 start and DRC).
mod speed_medium {
    use super::*;

    #[test]
    #[ignore = "needs kicad-cli (KiCad 10)"]
    fn c1_small_board_passes_kicad_drc() {
        let (_d, out) = routed("small", false, "c1");
        assert_eq!(kicad_drc(&out, false), Ok(()));
    }

    #[test]
    #[ignore = "needs kicad-cli (KiCad 10)"]
    fn c2_dense_board_passes_kicad_drc() {
        let (_d, out) = routed("dense", false, "c2-dense");
        assert_eq!(kicad_drc(&out, false), Ok(()));
    }

    #[test]
    #[ignore = "needs kicad-cli (KiCad 10)"]
    fn c2_four_layer_board_passes_kicad_drc() {
        let (_d, out) = routed("four", true, "c2-four");
        // Plane zones are refilled around the new vias, as KiCad does on 'B'.
        assert_eq!(kicad_drc(&out, true), Ok(()));
    }

    #[test]
    #[ignore = "needs kicad-cli (KiCad 10)"]
    fn c15_impossible_clearance_rule_fails_the_acceptance() {
        // Route with the normal rules, then let KiCad check with a 2 mm clearance: the
        // acceptance helper must report errors.
        let (d, out) = routed("small", false, "c15");
        std::fs::write(
            out.with_extension("kicad_dru"),
            "(version 1)\n(rule \"far\" (constraint clearance (min 2mm)))\n",
        )
        .expect("rules");
        let e = kicad_drc(&out, false).expect_err("DRC must fail");
        assert!(e.contains("errors"), "{e}");
        drop(d);
    }
}
