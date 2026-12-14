// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! One test per fixture of library/tests (`valid/*` and `invalid/*`), generated
//! by build.rs with the discovery rules of the CMake globs.

mod common;

include!(concat!(env!("OUT_DIR"), "/fixture_tests.rs"));
