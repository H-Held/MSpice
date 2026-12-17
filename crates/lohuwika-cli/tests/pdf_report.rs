// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#096: `lohuwika report ... --pdf` (eval C1 to C16). The PDF is checked by a small
//! reader in this file: cross reference, page size, fonts, text of the pages.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use support::{cli, Run, ROOT};

const DATE: &str = "2026-01-01T00:00:00Z";
const LAYOUT_JSON: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../lohuwika-layout/tests/fixtures/two_layer_small.info.json"
);

/// Scratch project folder, removed at the end.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        let p = support::unique_temp_dir("lohuwika-pdf-report");
        fs::create_dir_all(&p).expect("scratch");
        Self(p)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }

    fn write(&self, name: &str, text: &str) -> String {
        fs::write(self.0.join(name), text).expect("write");
        self.path(name)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Copy `examples/<name>/circuit.cir` into a new folder.
fn example(name: &str) -> Dir {
    let d = Dir::new();
    let text = fs::read_to_string(
        Path::new(ROOT)
            .join("examples")
            .join(name)
            .join("circuit.cir"),
    )
    .expect("example");
    d.write("circuit.cir", &text);
    d
}

/// `lohuwika run circuit.cir -o circuit.csv --report json circuit.json` in the folder.
fn run_project(d: &Dir) -> Run {
    cli(&[
        "run",
        &d.path("circuit.cir"),
        "-o",
        &d.path("circuit.csv"),
        "--report",
        "json",
        &d.path("circuit.json"),
    ])
}

fn report(args: &[&str]) -> Run {
    let mut all = vec!["report"];
    all.extend_from_slice(args);
    cli(&all)
}

/// What the test reader finds in a PDF.
struct Pdf {
    pages: usize,
    media_boxes: Vec<String>,
    font_subtypes: Vec<String>,
    /// Text of every `(...) Tj`, unescaped, in page order.
    texts: Vec<String>,
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay.get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|k| k + from)
}

/// Read the PDF: header, every xref offset at its object, pages, fonts, texts.
fn read_pdf(path: &str) -> Pdf {
    let b = fs::read(path).expect("pdf");
    assert!(b.starts_with(b"%PDF-1.7\n"), "header");
    assert!(b.ends_with(b"%%EOF\n"), "trailer end");
    let sx = b
        .windows(10)
        .rposition(|w| w == b"startxref\n")
        .expect("startxref");
    let tail = String::from_utf8_lossy(&b[sx + 10..]).into_owned();
    let xref: usize = tail
        .lines()
        .next()
        .and_then(|l| l.parse().ok())
        .expect("offset");
    assert!(b[xref..].starts_with(b"xref\n0 "), "xref at startxref");
    let table = String::from_utf8_lossy(&b[xref..]).into_owned();
    let mut lines = table.lines().skip(1);
    let count: usize = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|n| n.parse().ok())
        .expect("count");
    let mut objects = Vec::new();
    for (k, line) in lines.skip(1).take(count - 1).enumerate() {
        let off: usize = line[..10].parse().expect("offset");
        let head = format!("{} 0 obj\n", k + 1);
        assert!(b[off..].starts_with(head.as_bytes()), "object {}", k + 1);
        let end = find(&b, b"\nendobj\n", off).expect("endobj");
        objects.push(&b[off + head.len()..end]);
    }
    let mut pdf = Pdf {
        pages: 0,
        media_boxes: Vec::new(),
        font_subtypes: Vec::new(),
        texts: Vec::new(),
    };
    for o in &objects {
        let s = String::from_utf8_lossy(o);
        if s.starts_with("<< /Type /Page ") {
            pdf.pages += 1;
            let mb = s
                .split("/MediaBox [")
                .nth(1)
                .and_then(|r| r.split(']').next());
            pdf.media_boxes.push(mb.expect("MediaBox").to_owned());
        }
        if s.starts_with("<< /Type /Font ") {
            let sub = s
                .split("/Subtype /")
                .nth(1)
                .and_then(|r| r.split(' ').next());
            pdf.font_subtypes.push(sub.expect("Subtype").to_owned());
            assert!(s.contains("/CharProcs"), "Type 3 font carries its glyphs");
        }
        if s.starts_with("<< /Length ") {
            for t in s
                .split(") Tj")
                .filter_map(|p| p.rsplit_once(" (").map(|x| x.1))
            {
                pdf.texts.push(
                    t.replace("\\(", "(")
                        .replace("\\)", ")")
                        .replace("\\\\", "\\"),
                );
            }
        }
    }
    pdf
}

impl Pdf {
    fn has(&self, text: &str) -> bool {
        self.texts.iter().any(|t| t == text)
    }
}

/// C1: report of the RC example: A4, embedded fonts, every check with PASS.
#[test]
fn c1_report_of_an_example_is_a4_with_embedded_fonts_and_all_checks() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    let pdf_path = d.path("report.pdf");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path, "--date", DATE]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(
        r.out,
        format!("report: wrote {pdf_path} (3 checks, 0 FAIL)\n")
    );
    assert_eq!(r.err, "");
    let pdf = read_pdf(&pdf_path);
    // Title, summary, 3 check pages.
    assert_eq!(pdf.pages, 5);
    assert!(
        pdf.media_boxes.iter().all(|m| m == "0 0 595.28 841.89"),
        "A4 portrait"
    );
    assert_eq!(pdf.font_subtypes, ["Type3", "Type3"]);
    for name in ["v_tau", "rise", "vfinal"] {
        assert!(pdf.has(name), "summary names {name}");
    }
    assert_eq!(
        pdf.texts.iter().filter(|t| *t == "PASS").count(),
        6,
        "summary and pages"
    );
    assert!(pdf.has("2026-01-01 00:00:00 UTC"));
    assert!(pdf.has("circuit.json"), "source on the title page");
    assert!(pdf.has("circuit.csv"), "waveforms on the title page");
    assert!(pdf.has("time [s]"), "waveform plot");
    assert!(pdf.has("signal [V]"));
    assert!(
        pdf.texts
            .iter()
            .any(|t| t.contains(".check v_tau min=3.13 max=3.19")),
        "netlist excerpt"
    );
}

/// C1 with a FAIL: the summary shows it, exit stays 0.
#[test]
fn c1_failed_check_is_shown_as_fail() {
    let d = example("rc-lowpass");
    let text = fs::read_to_string(d.path("circuit.cir")).expect("netlist");
    d.write(
        "circuit.cir",
        &text.replace(".check rise min=2.17m max=2.22m", ".check rise max=1m"),
    );
    assert_eq!(run_project(&d).code, 3);
    let pdf_path = d.path("r.pdf");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path, "--date", DATE]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.ends_with("(3 checks, 1 FAIL)\n"), "{}", r.out);
    let pdf = read_pdf(&pdf_path);
    assert_eq!(pdf.texts.iter().filter(|t| *t == "FAIL").count(), 2);
}

/// C2: output folder that does not exist: E1301 with the OS reason, nothing written.
#[test]
fn c2_unwritable_output_gives_e1301_and_no_file() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    let target = d.0.join("missing").join("out.pdf");
    let t = target.to_string_lossy().into_owned();
    let r = report(&[&d.path("circuit.cir"), "--pdf", &t, "--date", DATE]);
    let reason = fs::write(d.0.join("missing").join("probe"), b"").expect_err("no folder");
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        format!("error E1301: cannot write report '{t}': {reason}\n")
    );
    assert_eq!(r.out, "");
    assert!(!d.0.join("missing").exists());
}

/// C2: the target is a folder: rename fails, the folder and its content stay, no temporary
/// file is left.
#[test]
fn c2_failed_rename_keeps_the_old_target() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    let target = d.0.join("out.pdf");
    fs::create_dir(&target).expect("dir");
    fs::write(target.join("keep"), b"old").expect("old");
    let t = target.to_string_lossy().into_owned();
    let r = report(&[&d.path("circuit.cir"), "--pdf", &t, "--date", DATE]);
    assert_eq!(r.code, 1);
    assert!(
        r.err
            .starts_with(&format!("error E1301: cannot write report '{t}': ")),
        "{}",
        r.err
    );
    assert_eq!(fs::read(target.join("keep")).expect("kept"), b"old");
    let leftovers: Vec<String> = fs::read_dir(&d.0)
        .expect("dir")
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

/// C3: `[report] checks` in the project file chooses the checks.
#[test]
fn c3_config_checks_choose_by_pattern() {
    let d = example("opamp-inverting");
    let text = fs::read_to_string(d.path("circuit.cir")).expect("netlist");
    d.write(
        "circuit.cir",
        &text.replace(".end", ".meas tran vin_pp pp v(in) from=1m to=3m\n.end"),
    );
    assert_eq!(run_project(&d).code, 0);
    d.write("circuit.lohuwika.toml", "[report]\nchecks = [\"vout_*\"]\n");
    let pdf_path = d.path("r.pdf");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path, "--date", DATE]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.ends_with("(3 checks, 0 FAIL)\n"), "{}", r.out);
    let pdf = read_pdf(&pdf_path);
    for name in ["vout_max", "vout_min", "vout_pp"] {
        assert!(pdf.has(name), "{name}");
    }
    assert!(!pdf.has("vin_pp"), "not chosen");
    // Project title from the file name.
    assert!(pdf.has("circuit"));
}

/// A project file with the old ending is still read; the new one wins. // alter-name-fallback
#[test]
fn old_project_file_ending_is_a_fallback() {
    let d = example("opamp-inverting");
    let text = fs::read_to_string(d.path("circuit.cir")).expect("netlist");
    d.write(
        "circuit.cir",
        &text.replace(".end", ".meas tran vin_pp pp v(in) from=1m to=3m\n.end"),
    );
    assert_eq!(run_project(&d).code, 0);
    d.write("circuit.mspice.toml", "[report]\nchecks = [\"vout_*\"]\n"); // alter-name-fallback
    let pdf_path = d.path("r.pdf");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path, "--date", DATE]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.ends_with("(3 checks, 0 FAIL)\n"), "{}", r.out);
    let pdf = read_pdf(&pdf_path);
    assert!(!pdf.has("vin_pp"), "not chosen");
    assert!(pdf.has("circuit"));
    // With both files the new ending wins: no `checks` filter, so `vin_pp` is reported too.
    d.write("circuit.lohuwika.toml", "[report]\n");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path, "--date", DATE]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(read_pdf(&pdf_path).has("vin_pp"));
}

/// C4: a pattern that matches nothing: E1300, no PDF.
#[test]
fn c4_pattern_without_match_gives_e1300() {
    let d = example("opamp-inverting");
    assert_eq!(run_project(&d).code, 0);
    d.write("circuit.lohuwika.toml", "[report]\nchecks = [\"nope_*\"]\n");
    let pdf_path = d.path("r.pdf");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path]);
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        "error E1300: report check pattern 'nope_*' matches no check\n"
    );
    assert!(!Path::new(&pdf_path).exists());
}

/// C5: `--checks a,b --exclude b`: only `a`, notice for `b`; the CLI wins over the config.
#[test]
fn c5_exclude_wins_with_a_notice() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    d.write("circuit.lohuwika.toml", "[report]\nchecks = [\"nope_*\"]\n");
    let pdf_path = d.path("r.pdf");
    let r = report(&[
        &d.path("circuit.cir"),
        "--pdf",
        &pdf_path,
        "--checks",
        "v_tau,rise",
        "--exclude",
        "rise",
        "--date",
        DATE,
    ]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.err, "notice: check 'rise' excluded\n");
    assert!(r.out.ends_with("(1 checks, 0 FAIL)\n"), "{}", r.out);
    let pdf = read_pdf(&pdf_path);
    assert!(pdf.has("v_tau"));
    assert!(!pdf.has("rise"));
    assert!(!pdf.has("vfinal"));
}

/// E1306: everything excluded.
#[test]
fn exclude_of_every_check_gives_e1306() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    let r = report(&[
        &d.path("circuit.cir"),
        "--pdf",
        &d.path("r.pdf"),
        "--exclude",
        "*",
    ]);
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        "error E1306: report selects no check (all excluded)\n"
    );
}

/// LoHuWiKa#130: an empty `--checks` value is a usage error (exit 2), no PDF; a single name
/// still selects that check.
#[test]
fn empty_checks_option_is_a_usage_error() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    let pdf_path = d.path("r.pdf");
    for value in ["", ",", " , "] {
        let r = report(&[
            &d.path("circuit.cir"),
            "--pdf",
            &pdf_path,
            "--checks",
            value,
        ]);
        assert_eq!(r.code, 2, "{value:?}: {}", r.err);
        assert_eq!(
            r.err,
            "lohuwika: error: option --checks needs at least one name or pattern\n\
             Run 'lohuwika --help' for usage.\n",
            "{value:?}"
        );
        assert!(r.out.is_empty());
        assert!(!Path::new(&pdf_path).exists());
    }
    let r = report(&[
        &d.path("circuit.cir"),
        "--pdf",
        &pdf_path,
        "--checks",
        "v_tau",
        "--date",
        DATE,
    ]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.ends_with("(1 checks, 0 FAIL)\n"), "{}", r.out);
    let pdf = read_pdf(&pdf_path);
    assert!(pdf.has("v_tau"));
    assert!(!pdf.has("rise"));
}

/// LoHuWiKa#130: `[report] checks = []` selects nothing: E1306 says the list is empty, not
/// `all excluded`.
#[test]
fn empty_checks_in_project_gives_e1306_empty_list() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    d.write("circuit.lohuwika.toml", "[report]\nchecks = []\n");
    let pdf_path = d.path("r.pdf");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path]);
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        "error E1306: report selects no check (empty check list)\n"
    );
    assert!(!Path::new(&pdf_path).exists());
}

fn kelvin_json() -> &'static str {
    r#"{"board":"b.kicad_pcb","board_sha256":"00","config":null,"config_sha256":null,"detail":"full","findings":[{"item":"R5","kind":"kelvin_asymmetric","message":"shunt R5: taps not symmetric (2.0000 % / 30.0000 %)"}],"group":null,"hint":null,"results":{},"tool":"kelvin","truncated":false,"warnings":[]}"#
}

/// C6: run results and layout results: both sources on the title page, layout checks chosen
/// by pattern.
#[test]
fn c6_run_and_layout_sources_on_the_title_page() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    fs::copy(LAYOUT_JSON, d.0.join("board-info.json")).expect("layout json");
    d.write("kelvin.json", kelvin_json());
    let pdf_path = d.path("r.pdf");
    let r = report(&[&d.0.to_string_lossy(), "--pdf", &pdf_path, "--date", DATE]);
    assert_eq!(r.code, 0, "{}", r.err);
    // 3 run checks, layout.info + 5 findings, layout.kelvin + 1 finding.
    assert!(r.out.ends_with("(11 checks, 8 FAIL)\n"), "{}", r.out);
    let pdf = read_pdf(&pdf_path);
    for f in ["circuit.json", "board-info.json", "kelvin.json"] {
        assert!(pdf.has(f), "{f}");
    }
    // Long names are cut in the summary; the heading of the check page has the full name.
    assert!(pdf.has("11. layout.kelvin.kelvin_asymmetric.R5"));
    assert!(pdf.has("shunt R5: taps not symmetric (2.0000 % / 30.0000 %)"));
    let r = report(&[
        &d.0.to_string_lossy(),
        "--pdf",
        &pdf_path,
        "--checks",
        "layout.kelvin.*",
        "--date",
        DATE,
    ]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.ends_with("(1 checks, 1 FAIL)\n"), "{}", r.out);
}

/// C7: no results at all: E1302, no PDF.
#[test]
fn c7_project_without_results_gives_e1302() {
    let d = example("rc-lowpass");
    d.write("other.json", "{\"name\": \"not a result\"}");
    let pdf_path = d.path("r.pdf");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path]);
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        "error E1302: no check results found; run the project first\n"
    );
    assert!(!Path::new(&pdf_path).exists());
}

/// C8: `--list-checks`: sorted names with source.
#[test]
fn c8_list_checks_sorted_with_source() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    d.write("kelvin.json", kelvin_json());
    let r = report(&[&d.path("circuit.cir"), "--list-checks"]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(
        r.out,
        "layout.kelvin\tkelvin.json\n\
         layout.kelvin.kelvin_asymmetric.R5\tkelvin.json\n\
         rise\tcircuit.json\n\
         v_tau\tcircuit.json\n\
         vfinal\tcircuit.json\n"
    );
}

/// C16: `--list-checks` without results: E1302.
#[test]
fn c16_list_checks_without_results_gives_e1302() {
    let d = example("rc-lowpass");
    let r = report(&[&d.path("circuit.cir"), "--list-checks"]);
    assert_eq!(r.code, 1);
    assert_eq!(r.out, "");
    assert_eq!(
        r.err,
        "error E1302: no check results found; run the project first\n"
    );
}

/// C11: same input and date: byte-identical files.
#[test]
fn c11_same_input_gives_identical_bytes() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    d.write("kelvin.json", kelvin_json());
    let a = d.path("a.pdf");
    let b = d.path("b.pdf");
    assert_eq!(
        report(&[&d.path("circuit.cir"), "--pdf", &a, "--date", DATE]).code,
        0
    );
    assert_eq!(
        report(&[&d.path("circuit.cir"), "--pdf", &b, "--date", DATE]).code,
        0
    );
    assert_eq!(fs::read(&a).expect("a"), fs::read(&b).expect("b"));
}

/// C12: one changed limit gives another file.
#[test]
fn c12_changed_limit_gives_other_bytes() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    let a = d.path("a.pdf");
    assert_eq!(
        report(&[&d.path("circuit.cir"), "--pdf", &a, "--date", DATE]).code,
        0
    );
    let text = fs::read_to_string(d.path("circuit.cir")).expect("netlist");
    d.write(
        "circuit.cir",
        &text.replace(
            ".check vfinal min=4.99 max=5.01",
            ".check vfinal min=4.98 max=5.01",
        ),
    );
    assert_eq!(run_project(&d).code, 0);
    let b = d.path("b.pdf");
    assert_eq!(
        report(&[&d.path("circuit.cir"), "--pdf", &b, "--date", DATE]).code,
        0
    );
    assert_ne!(fs::read(&a).expect("a"), fs::read(&b).expect("b"));
    let pdf = read_pdf(&b);
    assert!(pdf.has("[4.98, 5.01] V"));
}

/// C13: every relative link of `docs/api/report.md` exists.
#[test]
fn c13_report_doc_links_are_valid() {
    let (text, base) = support::repo_doc("docs/api/report.md");
    assert!(text.contains("## PDF report (`lohuwika report`)"));
    assert_eq!(support::broken_links(&text, &base), Vec::<String>::new());
}

/// C14: a broken link in a copy is found and named.
#[test]
fn c14_broken_link_in_a_copy_is_named() {
    let (text, base) = support::repo_doc("docs/api/report.md");
    let broken = text.replace("(layout.md#json---json)", "(layout-missing.md#json)");
    assert_ne!(broken, text, "link present");
    assert_eq!(support::broken_links(&broken, &base), ["layout-missing.md"]);
}

/// Project file: `netlist`, `title`, unknown key in `[report]` (E1304), unreadable project
/// (E1303), bad `[report] sources` (E1305), bad `--date` (E1307).
#[test]
fn project_file_and_its_errors() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    let proj = d.write(
        "rc.lohuwika.toml",
        "netlist = \"circuit.cir\"\n[report]\ntitle = \"RC filter\"\n",
    );
    let pdf_path = d.path("r.pdf");
    let r = report(&[&proj, "--pdf", &pdf_path, "--date", DATE]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(read_pdf(&pdf_path).has("RC filter"));

    d.write("rc.lohuwika.toml", "[report]\ncolour = \"red\"\n");
    let r = report(&[&proj, "--pdf", &pdf_path]);
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        format!("error E1304: invalid project file {proj}:2: unknown key 'colour' in [report]\n")
    );

    d.write("rc.lohuwika.toml", "[report]\nsources = [\"gone.json\"]\n");
    let r = report(&[&proj, "--pdf", &pdf_path]);
    let reason = fs::read(d.0.join("gone.json")).expect_err("missing");
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        format!("error E1305: cannot read report source 'gone.json': {reason}\n")
    );

    let missing = d.path("nothing.lohuwika.toml");
    let r = report(&[&missing, "--pdf", &pdf_path]);
    let reason = fs::metadata(&missing).expect_err("missing");
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        format!("error E1303: cannot read project '{missing}': {reason}\n")
    );

    let r = report(&[&proj, "--pdf", &pdf_path, "--date", "2026-02-30T00:00:00Z"]);
    assert_eq!(r.code, 2);
    assert_eq!(
        r.err,
        "error E1307: invalid --date '2026-02-30T00:00:00Z'; expected YYYY-MM-DDTHH:MM:SSZ\n"
    );
}

/// Folder with two project files: E1303 names both.
#[test]
fn folder_with_two_project_files_gives_e1303() {
    let d = example("rc-lowpass");
    d.write("a.lohuwika.toml", "");
    d.write("b.lohuwika.toml", "");
    let dir = d.0.to_string_lossy().into_owned();
    let r = report(&[&dir, "--list-checks"]);
    assert_eq!(r.code, 1);
    assert_eq!(
        r.err,
        format!(
            "error E1303: cannot read project '{dir}': several project files (a.lohuwika.toml, b.lohuwika.toml)\n"
        )
    );
}

/// Invalid netlist: its own error, exit 1, no PDF.
#[test]
fn invalid_netlist_fails_the_report() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    d.write("circuit.cir", "* broken\nR1 in out\n.tran 10u 10m\n.end\n");
    let pdf_path = d.path("r.pdf");
    let r = report(&[&d.path("circuit.cir"), "--pdf", &pdf_path]);
    assert_eq!(r.code, 1);
    assert!(r.err.contains("circuit.cir:2: error"), "{}", r.err);
    assert!(!Path::new(&pdf_path).exists());
}

/// Command line errors: exit 2.
#[test]
fn usage_errors() {
    let r = report(&[]);
    assert_eq!(r.code, 2);
    assert!(r
        .err
        .starts_with("lohuwika: error: report needs a project, netlist or folder\n"));
    let r = report(&["x.cir"]);
    assert_eq!(r.code, 2);
    assert!(r
        .err
        .starts_with("lohuwika: error: report needs --pdf <file> or --list-checks\n"));
    let r = report(&["x.cir", "--list-checks", "--watch"]);
    assert_eq!(r.code, 2);
    assert!(r
        .err
        .starts_with("lohuwika: error: --list-checks cannot be combined with --pdf or --watch\n"));
    let r = report(&["x.cir", "--pdf"]);
    assert_eq!(r.code, 2);
    assert!(r
        .err
        .starts_with("lohuwika: error: option --pdf needs a value\n"));
}

/// The title page shows the commit of a Git checkout (read from `.git`), else `none`.
#[test]
fn git_commit_on_the_title_page() {
    let d = example("rc-lowpass");
    assert_eq!(run_project(&d).code, 0);
    let pdf_path = d.path("r.pdf");
    assert_eq!(
        report(&[&d.path("circuit.cir"), "--pdf", &pdf_path, "--date", DATE]).code,
        0
    );
    let outside_git = !d.0.ancestors().any(|a| a.join(".git").exists());
    if outside_git {
        assert!(read_pdf(&pdf_path).has("none (not a Git checkout)"));
    }
    let hash = "0123456789abcdef0123456789abcdef01234567";
    fs::create_dir_all(d.0.join(".git/refs/heads")).expect("git");
    fs::write(d.0.join(".git/HEAD"), "ref: refs/heads/dev\n").expect("head");
    fs::write(d.0.join(".git/refs/heads/dev"), format!("{hash}\n")).expect("ref");
    assert_eq!(
        report(&[&d.path("circuit.cir"), "--pdf", &pdf_path, "--date", DATE]).code,
        0
    );
    assert!(read_pdf(&pdf_path).has(hash));
}

/// `--watch` (C9, C10). Fast class: median of 3 release runs 0.8 s (C9).
mod watch {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc::{channel, Receiver};
    use std::time::{Duration, Instant};

    /// Lines of standard output and standard error, tagged `out` / `err`.
    fn lines(child: &mut Child) -> Receiver<(String, Instant)> {
        let (tx, rx) = channel();
        let out = child.stdout.take().expect("stdout");
        let err = child.stderr.take().expect("stderr");
        let tx2 = tx.clone();
        std::thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                let _ = tx.send((format!("out: {l}"), Instant::now()));
            }
        });
        std::thread::spawn(move || {
            for l in BufReader::new(err).lines().map_while(Result::ok) {
                let _ = tx2.send((format!("err: {l}"), Instant::now()));
            }
        });
        rx
    }

    fn wait_for(
        rx: &Receiver<(String, Instant)>,
        prefix: &str,
        limit: Duration,
    ) -> (String, Instant) {
        let end = Instant::now() + limit;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            match rx.recv_timeout(left) {
                Ok((l, t)) if l.starts_with(prefix) => return (l, t),
                Ok(_) => {}
                Err(_) => panic!("no line '{prefix}' within {limit:?}"),
            }
        }
    }

    struct Watch(Child);

    impl Drop for Watch {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn start(d: &Dir, pdf: &str) -> (Watch, Receiver<(String, Instant)>) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_lohuwika"))
            .args([
                "report",
                &d.path("circuit.cir"),
                "--pdf",
                pdf,
                "--date",
                DATE,
                "--watch",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start lohuwika");
        let rx = lines(&mut child);
        wait_for(
            &rx,
            &format!("out: report: wrote {pdf} (3 checks"),
            Duration::from_secs(30),
        );
        (Watch(child), rx)
    }

    /// C9: change a limit and run again: new PDF within 2 s after the last change.
    #[test]
    fn c9_watch_regenerates_after_a_change() {
        let d = example("rc-lowpass");
        assert_eq!(run_project(&d).code, 0);
        let pdf = d.path("w.pdf");
        let (mut w, rx) = start(&d, &pdf);
        let before = fs::read(&pdf).expect("first pdf");
        let text = fs::read_to_string(d.path("circuit.cir")).expect("netlist");
        d.write(
            "circuit.cir",
            &text.replace(
                ".check vfinal min=4.99 max=5.01",
                ".check vfinal min=5.005 max=5.01",
            ),
        );
        assert_eq!(run_project(&d).code, 3);
        let last_change = Instant::now();
        // A regeneration between the netlist change and the end of the run may come
        // first; the one with the new result counts.
        let expected = format!("out: report: regenerated {pdf} (3 checks, 1 FAIL)");
        let (line, at) = wait_for(&rx, &expected, Duration::from_secs(10));
        assert_eq!(line, expected);
        let took = at.saturating_duration_since(last_change);
        assert!(took < Duration::from_secs(2), "took {took:?}");
        assert_ne!(fs::read(&pdf).expect("new pdf"), before);
        assert!(w.0.try_wait().expect("state").is_none(), "still watching");
        #[cfg(unix)]
        {
            let pid = w.0.id().to_string();
            let s = Command::new("kill")
                .args(["-INT", &pid])
                .status()
                .expect("kill");
            assert!(s.success());
            let end = Instant::now() + Duration::from_secs(5);
            let status = loop {
                if let Some(s) = w.0.try_wait().expect("wait") {
                    break s;
                }
                assert!(Instant::now() < end, "Ctrl+C did not end the watch");
                std::thread::sleep(Duration::from_millis(50));
            };
            assert_eq!(status.code(), Some(0), "Ctrl+C ends with exit 0");
        }
    }

    /// C10: an invalid netlist: the old PDF stays, one failure line, watching goes on.
    #[test]
    fn c10_failed_regeneration_keeps_the_old_pdf() {
        let d = example("rc-lowpass");
        assert_eq!(run_project(&d).code, 0);
        let pdf = d.path("w.pdf");
        let (mut w, rx) = start(&d, &pdf);
        let before = fs::read(&pdf).expect("first pdf");
        d.write("circuit.cir", "* broken\nR1 in out\n.tran 10u 10m\n.end\n");
        let (line, _) = wait_for(
            &rx,
            "err: report: regeneration failed: ",
            Duration::from_secs(10),
        );
        assert!(line.contains("circuit.cir:2: error"), "{line}");
        assert_eq!(
            fs::read(&pdf).expect("old pdf"),
            before,
            "old PDF unchanged"
        );
        std::thread::sleep(Duration::from_millis(300));
        assert!(w.0.try_wait().expect("state").is_none(), "still watching");
    }
}

/// LoHuWiKa#106 R7: a run report 1.2 with `power_states` (example `esp32s3-power`) is a
/// check source; its checks of the supply current are listed.
#[test]
fn power_checks_of_a_run_report_1_2() {
    let d = example("esp32s3-power");
    let power = fs::read_to_string(Path::new(ROOT).join("examples/esp32s3-power/power.csv"))
        .expect("power.csv");
    d.write("power.csv", &power);
    let library = Path::new(ROOT).join("library");
    let mut run = vec!["run", "--library", library.to_str().expect("path")];
    let (cir, csv, json, states) = (
        d.path("circuit.cir"),
        d.path("circuit.csv"),
        d.path("circuit.json"),
        d.path("power.csv"),
    );
    run.extend([
        cir.as_str(),
        "-o",
        &csv,
        "--report",
        "json",
        &json,
        "--power",
        &states,
    ]);
    let r = cli(&run);
    assert_eq!(r.code, 0, "{}", r.err);
    let lib = library.to_str().expect("path");
    // Without the library the netlist cannot be read.
    let r = report(&[&cir, "--list-checks"]);
    assert_eq!(r.code, 1);
    assert!(r.err.contains("xu1: subcircuit not defined"), "{}", r.err);
    let r = report(&[&cir, "--list-checks", "--library", lib]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(
        r.out,
        "drop\tcircuit.json\nipeak\tcircuit.json\nvmin\tcircuit.json\n"
    );
    let pdf = d.path("r.pdf");
    let r = report(&[&cir, "--pdf", &pdf, "--library", lib]);
    assert_eq!(r.code, 0, "{}", r.err);
    let text = read_pdf(&pdf);
    assert!(text.has("ipeak") && text.has("PASS"), "{:?}", text.texts);
}
