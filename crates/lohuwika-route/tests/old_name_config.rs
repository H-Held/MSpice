// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! The config file of the former tool name is still found next to the board; the new name wins.

use std::fs;
use std::path::PathBuf;

use lohuwika_route::config;

#[test]
fn route_config_falls_back_to_the_old_name() {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("lohuwika-oldcfg-{}-route", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create dir");
    let board = dir.join("board.kicad_pcb");
    fs::write(dir.join(config::OLD_DEFAULT_NAME), "").expect("write");
    let c = config::load(None, &board).expect("old name");
    assert_eq!(c.path.file_name().expect("name"), config::OLD_DEFAULT_NAME);
    fs::write(dir.join(config::DEFAULT_NAME), "").expect("write");
    let c = config::load(None, &board).expect("new name");
    assert_eq!(c.path.file_name().expect("name"), config::DEFAULT_NAME);
    let _ = fs::remove_dir_all(&dir);
}
