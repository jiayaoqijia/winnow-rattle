// Copyright 2026 The winnow-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the cases in the files named on the command line, which tests/oracle wrote, and compares what this
// library gives with what the Rust crate gave.

use winnow::error::{ContextError, ErrMode, ParseError};

// The error type that a function parser is named with.
pub type Fe = ContextError;

// What `parse` gives.
pub type Whole<O> = Result<O, ParseError<ContextError>>;

mod cases;

pub fn mode<O>(r: &Result<O, ErrMode<ContextError>>) -> u32 {
    match r {
        Ok(_) => 0,
        Err(ErrMode::Backtrack(_)) => 1,
        Err(ErrMode::Cut(_)) => 2,
    }
}

// The parser of the example: pairs `key=value` joined by `,`.
pub fn pairs(text: &[u8]) -> Whole<Vec<(&[u8], &[u8])>> {
    use winnow::combinator::{separated, separated_pair};
    use winnow::token::take_while;
    use winnow::Parser;
    let key = take_while(1.., (b'a'..=b'z', b'A'..=b'Z'));
    let value = take_while(1.., b'0'..=b'9');
    let mut list = separated(1.., separated_pair(key, b'=', value), b',');
    list.parse(text)
}

// The error of the `try_map` case.
#[derive(Drop)]
pub struct Long;

fn number(shown: &[u8]) -> u32 {
    let mut n: u32 = 0;
    for &c in shown {
        n = n.wrapping_mul(10).wrapping_add((c - b'0') as u32);
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<u32> {
    let mut all: Vec<u32> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]));
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn replay(data: &[u8]) -> (usize, usize) {
    let (mut passed, mut failed) = (0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let w = words(&data[start..i]);
            let name = std::str::from_utf8(w[0]).unwrap();
            let mut input: Vec<u8> = Vec::new();
            for n in numbers(w[1]) {
                input.push(n as u8);
            }
            let got = cases::answer(name, &input);
            if got == numbers(w[3]) {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("differs: {}", std::str::from_utf8(&data[start..i]).unwrap());
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed)
}

fn main() {
    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("{passed} passed, {failed} failed");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
