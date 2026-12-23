// Copyright 2026 The winnow-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark, with the Rust crate.

use winnow::error::{ContextError, ErrMode};

// The error type that a function parser is named with.
pub type Fe = ErrMode<ContextError>;

#[path = "../../src/times.rs"]
mod times;
#[path = "../../src/work.rs"]
mod work;

fn main() {
    times::all();
}
