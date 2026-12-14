// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/core_version_test.cpp (ctest `core_version`): linkage and exported version.

#[test]
fn version_string() {
    assert_eq!(lohuwika_core::version::version(), "0.1.0-dev");
}
