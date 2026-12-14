// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#124: one Ctrl+C handler per process for `route` and `report --watch`, called
//! in-process one after the other. On Unix a real SIGINT goes to this test process; elsewhere
//! `request_stop` stands in for it. Own test binary: the handler and the flag are per process.

mod support;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use support::{unique_temp_dir, ROOT};

const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../lohuwika-route/tests/fixtures"
);

/// Ctrl+C for this process. Only after a command installed the handler: without one, SIGINT
/// ends the test process.
fn ctrl_c() {
    #[cfg(unix)]
    {
        let st = std::process::Command::new("kill")
            .args(["-INT", &std::process::id().to_string()])
            .status()
            .expect("run kill");
        assert!(st.success(), "kill -INT failed");
    }
    #[cfg(not(unix))]
    lohuwika_cli::request_stop();
}

/// Standard error of `route`: presses Ctrl+C after the progress line of pass 1, then waits
/// 300 ms so the flag is set before the router looks at it again.
struct StopAfterPass1(Vec<u8>, bool);

impl Write for StopAfterPass1 {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.extend_from_slice(b);
        if !self.1 && String::from_utf8_lossy(&self.0).contains("route: pass 1:") {
            self.1 = true;
            ctrl_c();
            std::thread::sleep(Duration::from_millis(300));
        }
        Ok(b.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Output shared with the test thread.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Shared {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("lock")).into_owned()
    }
}

impl Write for Shared {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("lock").extend_from_slice(b);
        Ok(b.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn route_twice_then_watch_in_one_process() {
    let d = unique_temp_dir("lohuwika-cli-interrupt");
    fs::create_dir_all(&d).expect("scratch");
    let board = d.join("small.kicad_pcb");
    fs::copy(Path::new(FIXTURES).join("small.kicad_pcb"), &board).expect("copy board");
    let board = board.to_string_lossy().into_owned();

    // Ctrl+C after pass 1: state saved, exit 130.
    let mut err = StopAfterPass1(Vec::new(), false);
    let code = lohuwika_cli::run(&args(&["route", &board]), &mut Vec::new(), &mut err);
    let text = String::from_utf8_lossy(&err.0).into_owned();
    assert_eq!(code, 130, "{text}");
    assert!(
        text.contains("route: interrupted after pass 1; state saved to '"),
        "{text}"
    );
    assert!(!d.join("small-routed.kicad_pcb").exists());

    // Positive: the next `route` in the same process routes normally (the flag was reset).
    let mut err = Vec::new();
    let code = lohuwika_cli::run(&args(&["route", &board]), &mut Vec::new(), &mut err);
    let text = String::from_utf8_lossy(&err).into_owned();
    assert_eq!(code, 0, "{text}");
    assert!(d.join("small-routed.kicad_pcb").is_file());

    // Negative: `report --watch` after `route`: Ctrl+C ends the watch with exit 0 within 2 s.
    let cir = d.join("circuit.cir");
    fs::copy(
        Path::new(ROOT).join("examples/rc-lowpass/circuit.cir"),
        &cir,
    )
    .expect("copy example");
    let (cir, pdf) = (
        cir.to_string_lossy().into_owned(),
        d.join("report.pdf").to_string_lossy().into_owned(),
    );
    let (csv, json) = (
        d.join("circuit.csv").to_string_lossy().into_owned(),
        d.join("circuit.json").to_string_lossy().into_owned(),
    );
    let run = args(&["run", &cir, "-o", &csv, "--report", "json", &json]);
    assert_eq!(lohuwika_cli::run(&run, &mut Vec::new(), &mut Vec::new()), 0);
    let (out, err) = (Shared::default(), Shared::default());
    let watch = {
        let (mut out, mut err) = (out.clone(), err.clone());
        let a = args(&[
            "report",
            &cir,
            "--pdf",
            &pdf,
            "--date",
            "2026-01-01T00:00:00Z",
            "--watch",
        ]);
        std::thread::spawn(move || lohuwika_cli::run(&a, &mut out, &mut err))
    };
    let end = Instant::now() + Duration::from_secs(60);
    while !out.text().contains("report: wrote") {
        assert!(
            !watch.is_finished() && Instant::now() < end,
            "watch did not start: {} {}",
            out.text(),
            err.text()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // Pressed again until the watch ends: a press before the watch reset the flag is lost.
    let first = Instant::now();
    while !watch.is_finished() {
        assert!(
            first.elapsed() < Duration::from_secs(2),
            "Ctrl+C did not end the watch within 2 s"
        );
        ctrl_c();
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(watch.join().expect("watch thread"), 0, "{}", err.text());
    let _ = fs::remove_dir_all(&d);
}
