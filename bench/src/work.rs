// Copyright 2026 The winnow-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The parsers of the benchmark. bench/src/main.rs runs them with this library, bench/rust/src/main.rs with the Rust
// crate; each names `Fe`, the error type of a function parser.

use crate::Fe;
use winnow::ascii::{alpha1, dec_uint, digit1, hex_uint, multispace0};
use winnow::combinator::{alt, preceded, repeat, separated, separated_pair};
use winnow::error::ErrMode;
use winnow::error::ContextError;
use winnow::token::{take_until, take_while};
use winnow::Parser;

type Out<O> = Result<O, ErrMode<ContextError>>;

// The length of the run of digits at the front.
pub fn digits(text: &[u8]) -> usize {
    let mut i = text;
    let r: Out<&[u8]> = digit1::<&[u8], Fe>.parse_next(&mut i);
    match r {
        Ok(s) => s.len(),
        Err(_) => 0,
    }
}

// The sum of a list of numbers joined by `,`.
pub fn numbers(text: &[u8]) -> u64 {
    let mut i = text;
    let r: Out<Vec<u64>> = separated(1.., dec_uint::<&[u8], u64, Fe>, b',').parse_next(&mut i);
    let mut sum: u64 = 0;
    if let Ok(all) = r {
        for n in all {
            sum = sum.wrapping_add(n);
        }
    }
    sum
}

// The sum of a list of hexadecimal numbers joined by `,`.
pub fn hex(text: &[u8]) -> u64 {
    let mut i = text;
    let r: Out<Vec<u32>> = separated(1.., hex_uint::<&[u8], u32, Fe>, b',').parse_next(&mut i);
    let mut sum: u64 = 0;
    if let Ok(all) = r {
        for n in all {
            sum = sum.wrapping_add(n as u64);
        }
    }
    sum
}

// The number of words, each after spaces.
pub fn words(text: &[u8]) -> usize {
    let mut i = text;
    let r: Out<usize> = repeat(0.., preceded(multispace0::<&[u8], Fe>, alpha1::<&[u8], Fe>)).parse_next(&mut i);
    match r {
        Ok(n) => n,
        Err(_) => 0,
    }
}

// The number of tokens `ab` or `cd`.
pub fn tokens(text: &[u8]) -> usize {
    let mut i = text;
    let r: Out<usize> = repeat(0.., alt(("ab", "cd"))).parse_next(&mut i);
    match r {
        Ok(n) => n,
        Err(_) => 0,
    }
}

// Where `==` first is.
pub fn until(text: &[u8]) -> usize {
    let mut i = text;
    let r: Out<&[u8]> = take_until(0.., "==").parse_next(&mut i);
    match r {
        Ok(s) => s.len(),
        Err(_) => 0,
    }
}

// The number of pairs `key=value`, joined by `,`, of the whole text.
pub fn pairs(text: &[u8]) -> usize {
    let mut i = text;
    let key = take_while(1.., (b'a'..=b'z', b'A'..=b'Z'));
    let value = take_while(1.., b'0'..=b'9');
    let r: Out<Vec<(&[u8], &[u8])>> = separated(1.., separated_pair(key, b'=', value), b',').parse_next(&mut i);
    match r {
        Ok(all) => all.len(),
        Err(_) => 0,
    }
}
