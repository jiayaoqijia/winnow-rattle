// Copyright 2026 The winnow-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times each parser on about a megabyte of input, here and with the Rust crate.

use std::hint::black_box;
use std::time::Instant;

use crate::work;

const RUNS: usize = 31;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 33) as u32
    }
}

// The least time of all runs, and the megabytes a second.
fn report<F: FnMut() -> u64>(name: &str, size: usize, mut all: F) {
    let mut best = u64::MAX;
    let mut answer = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        answer = all();
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let rate = size as u64 * 1000 / best.max(1);
    println!("{:<10} {:>8}.{:02} us {:>6} MB/s   ({})", name, best / 1000, best % 1000 / 10, rate, answer);
}

fn digit(random: &mut Random) -> u8 {
    b'0' + (random.next() % 10) as u8
}

pub fn all() {
    let mut random = Random { state: 20261223 };
    let size = 1 << 20;
    let mut digits: Vec<u8> = Vec::new();
    let mut numbers: Vec<u8> = Vec::new();
    let mut hex: Vec<u8> = Vec::new();
    let mut words: Vec<u8> = Vec::new();
    let mut tokens: Vec<u8> = Vec::new();
    let mut pairs: Vec<u8> = Vec::new();
    while digits.len() < size {
        digits.push(digit(&mut random));
    }
    while numbers.len() < size {
        if !numbers.is_empty() {
            numbers.push(b',');
        }
        // `dec_uint` reads no leading zero.
        numbers.push(b'1' + (random.next() % 9) as u8);
        for _ in 0..random.next() % 12 {
            numbers.push(digit(&mut random));
        }
    }
    while hex.len() < size {
        if !hex.is_empty() {
            hex.push(b',');
        }
        for _ in 0..1 + random.next() % 8 {
            hex.push(b"0123456789abcdefABCDEF"[(random.next() % 22) as usize]);
        }
    }
    while words.len() < size {
        for _ in 0..1 + random.next() % 3 {
            words.push(b" \t\n"[(random.next() % 3) as usize]);
        }
        for _ in 0..1 + random.next() % 9 {
            words.push(b'a' + (random.next() % 26) as u8);
        }
    }
    while tokens.len() < size {
        if random.next() % 2 == 0 {
            tokens.push(b'a');
            tokens.push(b'b');
        } else {
            tokens.push(b'c');
            tokens.push(b'd');
        }
    }
    while pairs.len() < size {
        if !pairs.is_empty() {
            pairs.push(b',');
        }
        for _ in 0..1 + random.next() % 8 {
            pairs.push(b'a' + (random.next() % 26) as u8);
        }
        pairs.push(b'=');
        for _ in 0..1 + random.next() % 6 {
            pairs.push(digit(&mut random));
        }
    }
    let mut until = words.clone();
    until.push(b'=');
    until.push(b'=');

    report("digit1", digits.len(), || work::digits(black_box(&digits)) as u64);
    report("dec_uint", numbers.len(), || work::numbers(black_box(&numbers)));
    report("hex_uint", hex.len(), || work::hex(black_box(&hex)));
    report("words", words.len(), || work::words(black_box(&words)) as u64);
    report("alt", tokens.len(), || work::tokens(black_box(&tokens)) as u64);
    report("take_until", until.len(), || work::until(black_box(&until)) as u64);
    report("pairs", pairs.len(), || work::pairs(black_box(&pairs)) as u64);
}
