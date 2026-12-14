// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Config files of the former tool name are still found next to the board; the new name wins.

use std::fs;
use std::path::{Path, PathBuf};

use lohuwika_layout::{config, mech};

struct Dir(PathBuf);

impl Dir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("lohuwika-oldcfg-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("create dir");
        Dir(p)
    }
    fn board(&self) -> PathBuf {
        self.0.join("board.kicad_pcb")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn file_name(p: &Path) -> String {
    p.file_name().expect("name").to_string_lossy().into_owned()
}

#[test]
fn layout_config_falls_back_to_the_old_name() {
    let d = Dir::new("layout");
    assert!(config::load(None, &d.board())
        .expect("none")
        .path
        .as_os_str()
        .is_empty());
    fs::write(d.0.join(config::OLD_DEFAULT_NAME), "").expect("write");
    let c = config::load(None, &d.board()).expect("old name");
    assert_eq!(file_name(&c.path), config::OLD_DEFAULT_NAME);
    fs::write(d.0.join(config::DEFAULT_NAME), "").expect("write");
    let c = config::load(None, &d.board()).expect("new name");
    assert_eq!(file_name(&c.path), config::DEFAULT_NAME);
}

#[test]
fn mech_config_falls_back_to_the_old_name() {
    let d = Dir::new("mech");
    fs::write(d.0.join(mech::config::OLD_DEFAULT_NAME), "").expect("write");
    let c = mech::config::load(None, &d.board()).expect("old name");
    assert_eq!(file_name(&c.path), mech::config::OLD_DEFAULT_NAME);
    fs::write(d.0.join(mech::config::DEFAULT_NAME), "").expect("write");
    let c = mech::config::load(None, &d.board()).expect("new name");
    assert_eq!(file_name(&c.path), mech::config::DEFAULT_NAME);
}
