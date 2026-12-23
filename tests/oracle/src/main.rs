// Copyright 2026 The winnow-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random inputs with what the Rust crate gives for each case, to the file named on the command line. A line is
// `NAME INPUT = ANSWER`: the input's bytes and the answer's numbers have commas between them, and `-` is empty.

use winnow::error::{ContextError, ErrMode, ParseError};

// The error type that a function parser is named with.
pub type Fe = ErrMode<ContextError>;

// What `parse` gives.
pub type Whole<'a, O> = Result<O, ParseError<&'a [u8], ContextError>>;

#[path = "../../vector_test/src/cases.rs"]
mod cases;

pub fn mode<O>(r: &Result<O, ErrMode<ContextError>>) -> u32 {
    match r {
        Ok(_) => 0,
        Err(ErrMode::Backtrack(_)) => 1,
        Err(ErrMode::Cut(_)) => 2,
        Err(ErrMode::Incomplete(_)) => 9,
    }
}

// The error of the `try_map` case.
#[derive(Debug)]
pub struct Long;

impl std::fmt::Display for Long {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "too long")
    }
}

impl std::error::Error for Long {}

// The parser of the example: pairs `key=value` joined by `,`.
pub fn pairs(text: &[u8]) -> Whole<'_, Vec<(&[u8], &[u8])>> {
    use winnow::combinator::{separated, separated_pair};
    use winnow::token::take_while;
    use winnow::Parser;
    let key = take_while::<_, &[u8], ContextError>(1.., (b'a'..=b'z', b'A'..=b'Z'));
    let value = take_while::<_, &[u8], ContextError>(1.., b'0'..=b'9');
    let mut list = separated(1.., separated_pair(key, b'=', value), b',');
    list.parse(text)
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }
}

// Letters, digits and the bytes that the parsers look for, with digits and `a`, `b` more often.
const BYTES: &[u8] = b"0123456789000111999aabbbcxyzAZ==,,(-+);  \t\r\n\nfF";

fn shown(items: &[u32]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    items.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

// Inputs of the key=value grammar, some of them broken in one place.
fn pairs_text(random: &mut Random) -> Vec<u8> {
    let mut text = Vec::new();
    for n in 0..1 + random.below(4) {
        if n > 0 {
            text.push(b',');
        }
        for _ in 0..1 + random.below(4) {
            text.push(b"abzAZ"[random.below(5) as usize]);
        }
        text.push(b'=');
        for _ in 0..1 + random.below(4) {
            text.push(b'0' + random.below(10) as u8);
        }
    }
    if random.below(3) == 0 {
        let at = random.below(text.len() as u64 + 1) as usize;
        text.insert(at, BYTES[random.below(BYTES.len() as u64) as usize]);
    }
    text
}

fn main() {
    let file = std::env::args().nth(1).expect("name the file to write");
    if let Some(folder) = std::path::Path::new(&file).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut random = Random(20261223);
    let mut out = String::new();
    for round in 0..2000 {
        for name in cases::NAMES {
            let input: Vec<u8> = if name == "pairs" && round % 2 == 0 {
                pairs_text(&mut random)
            } else {
                // Some long runs of digits, for the overflows of the numbers.
                let longest = if round % 8 == 0 { 30 } else { 8 };
                let n = random.below(longest + 1);
                (0..n).map(|_| BYTES[random.below(BYTES.len() as u64) as usize]).collect()
            };
            let answer = cases::answer(name, &input);
            let shown_input: Vec<u32> = input.iter().map(|&b| b as u32).collect();
            out.push_str(&format!("{name} {} = {}\n", shown(&shown_input), shown(&answer)));
        }
    }
    std::fs::write(&file, out).unwrap();
}
