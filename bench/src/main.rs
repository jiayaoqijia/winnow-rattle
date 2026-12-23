// Copyright 2026 The winnow-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark, with this library. bench/rust runs the same with the Rust crate.

use winnow::error::ContextError;

// The error type that a function parser is named with.
pub type Fe = ContextError;

mod times;
mod work;

fn main() {
    times::all();
}
