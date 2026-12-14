// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Helpers of the layout tests: fixtures, scratch copies, JSON runs.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use lohuwika_layout::{run, LayoutError, Options};
use serde_json::Value;

pub const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

pub fn fixture(name: &str) -> PathBuf {
    Path::new(FIXTURES).join(name)
}

/// Empty scratch directory of one test; removed on drop.
pub struct Dir(pub PathBuf);

impl Dir {
    pub fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("lohuwika-layout-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("scratch directory");
        Self(p)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Copy a fixture into the directory; returns the copy.
    pub fn copy(&self, name: &str) -> PathBuf {
        let to = self.0.join(name);
        fs::copy(fixture(name), &to).expect("copy fixture");
        to
    }

    pub fn write(&self, name: &str, text: &str) -> PathBuf {
        let to = self.0.join(name);
        fs::write(&to, text).expect("write file");
        to
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Options for `info --json` on `board`.
pub fn info(board: &Path) -> Options {
    let mut o = Options::new("info", board);
    o.json = true;
    o
}

/// Run and parse the JSON answer.
pub fn json(opts: &Options) -> Value {
    let out = run(opts).expect("layout run");
    serde_json::from_str(&out.stdout).expect("JSON answer")
}

/// Run and expect an error.
pub fn error(opts: &Options) -> LayoutError {
    run(opts).expect_err("layout error expected")
}
