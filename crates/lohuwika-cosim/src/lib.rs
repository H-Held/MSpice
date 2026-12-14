// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Co-simulation of a circuit with firmware endpoints (LoHuWiKa#057, task SIL-01, engine
//! side): the engine is time master and drives one or more endpoints (lohuwika-emu or a
//! hardware adapter) over the protocol of `docs/protocol/DRAFT.md`.
//!
//! - [`config`]: the `--cosim` TOML file.
//! - [`value`], [`transport`], [`protocol`], [`session`]: data model, CBOR and JSON
//!   framing, messages, one connection.
//! - [`pins`]: output events as drive segments, threshold detector, UART.
//! - [`run`](mod@run): the time loop.
//!
//! User documentation: `docs/api/cosim.md`.
//!
//! ```
//! let cfg = lohuwika_cosim::config::parse(
//!     "[[endpoint]]\nname = \"u1\"\naddress = \"tcp:127.0.0.1:4000\"\n\
//!      [[endpoint.pin]]\npin = \"PB5\"\nnet = \"led\"\nmode = \"out\"\n\
//!      v_high = 3.3\nv_low = 0.0\nr_out = 25.0\n",
//! )
//! .unwrap();
//! assert_eq!(cfg.endpoints[0].pins[0].net, "led");
//! ```

pub mod config;
pub mod error;
pub mod pins;
pub mod protocol;
pub mod run;
pub mod session;
pub mod transport;
pub mod value;

pub use error::CosimError;
