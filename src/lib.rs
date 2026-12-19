// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! Engine for the SN12C Linux HP-12C recreation: the calculator state, the HP-12C
//! firmware arithmetic, and the display. The GUI lives in the binary crate.

pub mod calculator;
pub mod dd;
pub mod decimal;
pub mod finance;
pub mod firmware;
pub mod functions;
pub mod op;
pub mod program;

pub use calculator::{CalcError, Key, Lcd, LcdCell};
pub use decimal::{DecimalFloat, Format, NumberEntry};
pub use op::{Arithmetic, Fn, Op, Parse};
