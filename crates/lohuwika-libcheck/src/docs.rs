// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Long explanations of the diagnostic codes, embedded at build time from
//! library/docs/errors (see build.rs).

include!(concat!(env!("OUT_DIR"), "/explain_data.rs"));
