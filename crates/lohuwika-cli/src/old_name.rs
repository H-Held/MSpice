// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Binary of the former tool name: same behaviour as `lohuwika`, so old scripts keep working.

fn main() -> std::process::ExitCode {
    lohuwika_cli::run_main()
}
