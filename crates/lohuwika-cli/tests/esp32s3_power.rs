// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#106: example `examples/esp32s3-power`. Stimulus run (C10), firmware run with the
//! `power` messages of the real firmware played by a scripted endpoint (C8, C9). Module
//! `speed_slow` (ignored, Linux): the real firmware in lohuwika-emu.
#![allow(clippy::unwrap_used)]

#[path = "../../lohuwika-cosim/tests/support/fake.rs"]
mod fake;
mod support;

use fake::{Fake, Script};
use serde_json::{json, Value};
use support::{cli, meas_row, Run, Scratch, ROOT};

const LIB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../library");

fn example(name: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}/examples/esp32s3-power/{name}")).unwrap()
}

/// `text` with `from` replaced once.
fn edit(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from}");
    text.replacen(from, to, 1)
}

/// Result column (`PASS`, `FAIL`) of each check.
fn results(r: &Run, names: &[&str]) -> Vec<String> {
    names
        .iter()
        .map(|n| meas_row(&r.err, n)[5].clone())
        .collect()
}

/// Table of standard error, as in the README.
fn table(err: &str) -> String {
    err.lines()
        .filter(|l| l.contains(" | "))
        .map(|l| format!("{l}\n"))
        .collect()
}

fn stimulus_run(circuit: &str, power: bool) -> Run {
    let mut s = Scratch::new();
    let cir = s.write("c.cir", circuit);
    let csv = s.write("p.csv", &example("power.csv"));
    // The CSV is not checked; a file in the scratch folder, not standard output.
    let out = s.write("out.csv", "");
    let mut args = vec!["run", "--library", LIB, cir.as_str(), "-o", out.as_str()];
    if power {
        args.extend(["--power", csv.as_str()]);
    }
    let mut r = cli(&args);
    r.out.clear();
    r
}

const CHECKS: [&str; 3] = ["drop", "ipeak", "vmin"];

#[test]
fn stimulus_run_passes_as_in_the_readme() {
    let r = stimulus_run(&example("circuit.cir"), true);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(example("README.md").contains(&table(&r.err)), "{}", r.err);
}

// C10: without the 22 uF capacitor the chip pin falls below 3.0 V.
#[test]
fn c10_without_the_capacitor_the_supply_check_fails() {
    let cir = edit(&example("circuit.cir"), "C1 vdd 0 22u\n", "");
    let r = stimulus_run(&cir, true);
    assert_eq!(r.code, 3, "{}", r.err);
    assert_eq!(results(&r, &CHECKS), ["PASS", "PASS", "FAIL"]);
    let vmin: f64 = meas_row(&r.err, "vmin")[1].parse().unwrap();
    assert!(vmin < 2.5, "{vmin}");
}

// Without the stimulus file: no sleep, no TX.
#[test]
fn without_the_stimulus_file_sleep_and_tx_fail() {
    let r = stimulus_run(&example("circuit.cir"), false);
    assert_eq!(r.code, 3, "{}", r.err);
    assert_eq!(results(&r, &CHECKS), ["FAIL", "FAIL", "PASS"]);
}

/// `power` messages of `examples/esp32s3/power` in lohuwika-emu, taken from a run of the
/// real firmware (2026-12-17, lohuwika-emu `ec93942`): ps, state, clock.
const FIRMWARE: [(u64, &str, Option<u64>); 18] = [
    (0, "active", Some(80_000_000)),
    (12_266_520_000, "active", Some(40_000_000)),
    (12_266_964_000, "active", Some(80_000_000)),
    (13_754_444_000, "active", Some(40_000_000)),
    (22_825_420_000, "active", Some(80_000_000)),
    (39_026_564_000, "active", Some(160_000_000)),
    (40_915_732_000, "idle", None),
    (50_862_872_000, "active", Some(160_000_000)),
    (50_866_076_000, "active", Some(80_000_000)),
    (50_899_272_000, "idle", None),
    (60_866_204_000, "active", Some(80_000_000)),
    (60_872_840_000, "idle", None),
    (70_863_968_000, "active", Some(80_000_000)),
    (70_872_892_000, "idle", None),
    (80_865_680_000, "active", Some(80_000_000)),
    (80_874_880_000, "idle", None),
    (90_865_404_000, "active", Some(80_000_000)),
    (90_874_804_000, "idle", None),
];

/// Run `firmware.cir` with `toml` against `address`.
fn firmware_run(cir: &str, toml: &str) -> Run {
    let mut s = Scratch::new();
    let cir = s.write("f.cir", cir);
    let cfg = s.write("f.toml", toml);
    let out = s.write("out.csv", "");
    let mut r = cli(&["run", "--library", LIB, &cir, "--cosim", &cfg, "-o", &out]);
    r.out.clear();
    r
}

/// Firmware run against a scripted endpoint that sends the messages of the real firmware
/// when `power` was agreed: it offers `power` when `offer`, the engine asks for it when the
/// config keeps `part`.
fn scripted(offer: bool, toml_edit: (&str, &str)) -> Run {
    let agreed = offer && toml_edit.0.is_empty();
    let outputs: Vec<Value> = FIRMWARE
        .iter()
        .map(|&(t, state, clock)| {
            let mut m = json!({"type": "power", "t": t, "domain": "cpu", "state": state});
            if let Some(hz) = clock {
                m["clock_hz"] = hz.into();
            }
            m
        })
        .filter(|_| agreed)
        .collect();
    let mut capabilities = vec!["pwm", "pulses", "uart", "sample"];
    if offer {
        capabilities.push("power");
    }
    let fake = Fake::start(Script {
        capabilities,
        pins: vec![("GPIO43", vec!["out"])],
        outputs,
        ..Script::default()
    });
    let toml = edit(
        &example("firmware.toml"),
        "tcp:127.0.0.1:4000",
        &fake.address(),
    );
    // The scripted endpoint speaks JSON only.
    let toml = edit(
        &toml,
        "target = \"esp32s3\"",
        "target = \"scripted\"\nencoding = \"json\"",
    );
    let toml = edit(&toml, toml_edit.0, toml_edit.1);
    let r = firmware_run(&example("firmware.cir"), &toml);
    fake.finish();
    r
}

const FW_CHECKS: [&str; 4] = ["iboot", "ifast", "iidle", "vmin"];

// C8: the current follows active, idle and the CPU clock.
#[test]
fn c08_firmware_messages_pass_as_in_the_readme() {
    let r = scripted(true, ("", ""));
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(example("README.md").contains(&table(&r.err)), "{}", r.err);
}

// C9: endpoint without `power`: notice once, default state, checks of boot and idle fail.
#[test]
fn c09_endpoint_without_power() {
    let r = scripted(false, ("", ""));
    assert_eq!(r.code, 3, "{}", r.err);
    let notice = "lohuwika: notice: cosim: u1: endpoint sends no power messages; xu1 stays in \
                  its default power states\n";
    assert!(r.err.starts_with(notice), "{}", r.err);
    assert_eq!(r.err.matches("notice").count(), 1, "{}", r.err);
    assert_eq!(results(&r, &FW_CHECKS), ["FAIL", "PASS", "FAIL", "PASS"]);
}

// Without `part` the engine offers no `power`: same result as C9, without the notice.
#[test]
fn without_part_the_current_stays() {
    let r = scripted(true, ("part = \"XU1\"\n", ""));
    assert_eq!(r.code, 3, "{}", r.err);
    assert!(!r.err.contains("notice"), "{}", r.err);
    assert_eq!(results(&r, &FW_CHECKS), ["FAIL", "PASS", "FAIL", "PASS"]);
}

// C8 with the real firmware. Needs env LOHUWIKA_EMU (binary) and LOHUWIKA_EMU_ROOT
// (lohuwika-emu checkout with QEMU and `downloads/examples/esp32s3/power.bin`):
// `cargo test --release -p lohuwika-cli --test esp32s3_power -- --ignored`.
#[cfg(target_os = "linux")]
mod speed_slow {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    struct Emu(Child);

    impl Drop for Emu {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    #[ignore = "needs lohuwika-emu with ESP32-S3 QEMU: env LOHUWIKA_EMU, LOHUWIKA_EMU_ROOT"]
    fn c08_real_firmware() {
        let emu = std::env::var("LOHUWIKA_EMU").expect("LOHUWIKA_EMU");
        let root = std::env::var("LOHUWIKA_EMU_ROOT").expect("LOHUWIKA_EMU_ROOT");
        let mut child = Emu(Command::new(emu)
            .current_dir(root)
            .args(["serve", "--target", "esp32s3"])
            .args(["--firmware", "downloads/examples/esp32s3/power.bin"])
            .args(["--listen", "tcp:127.0.0.1:0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap());
        let mut line = String::new();
        BufReader::new(child.0.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let address = line
            .trim()
            .strip_prefix("listening on ")
            .expect("lohuwika-emu did not start, see its error above")
            .to_owned();
        let toml = edit(&example("firmware.toml"), "tcp:127.0.0.1:4000", &address);
        let r = firmware_run(&example("firmware.cir"), &toml);
        assert!(child.0.wait().unwrap().success());
        assert_eq!(r.code, 0, "{}", r.err);
        assert!(example("README.md").contains(&table(&r.err)), "{}", r.err);
    }
}
