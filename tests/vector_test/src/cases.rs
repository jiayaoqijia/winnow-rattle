// Copyright 2026 The winnow-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What each case gives on an input, as numbers. tests/oracle and tests/vector_test both use this file, each with its
// own `winnow`, `mode`, `pairs`, `Fe`, `Long` and `Whole`: the Rust crate in one and this library in the other.
//
// The answer of a parser run with `parse_next` is its mode (0 for a value, 1 for a `Backtrack`, 2 for a `Cut`), the
// length of the input that is left, then the value: a slice as its bytes, a number as itself, a list of slices as the
// length and bytes of each. The answer of a run with `parse` is 0 and the value, or 3 and the offset of the error.

use crate::{mode, pairs, Fe, Long, Whole};
use winnow::ascii::{alpha1, dec_int, dec_uint, digit1, hex_uint, line_ending, multispace0, space0};
use winnow::combinator::{
    alt, cut_err, delimited, eof, fail, not, opt, peek, preceded, repeat, separated, separated_pair, terminated,
};
use winnow::error::{ContextError, ErrMode};
use winnow::token::{any, literal, none_of, one_of, rest, take, take_till, take_until, take_while};
use winnow::Parser;

type Out<O> = Result<O, ErrMode<ContextError>>;

pub const NAMES: [&str; 46] = [
    "any", "one_of", "none_of", "literal", "take", "take_while", "take_while_bounded", "take_till", "take_until",
    "rest", "digit1", "alpha1", "space0", "multispace0", "line_ending", "dec_uint_u8", "dec_uint_u32",
    "dec_uint_u64", "dec_int_i8", "dec_int_i32", "hex_uint_u16", "alt", "alt3", "opt", "repeat", "repeat_bounded",
    "repeat_stuck", "separated", "separated1", "delimited", "preceded", "terminated", "separated_pair", "eof", "not",
    "peek", "cut_err", "fail", "verify", "try_map", "value", "void", "map", "take_both", "parse", "pairs",
];

fn bytes(out: &mut Vec<u32>, s: &[u8]) {
    for &b in s {
        out.push(b as u32);
    }
}

fn slices(out: &mut Vec<u32>, all: &[&[u8]]) {
    for s in all {
        out.push(s.len() as u32);
        bytes(out, s);
    }
}

fn start<O>(r: &Out<O>, left: &[u8]) -> Vec<u32> {
    let mut out = Vec::new();
    out.push(mode(r));
    out.push(left.len() as u32);
    out
}

fn slice(r: Out<&[u8]>, left: &[u8]) -> Vec<u32> {
    let mut out = start(&r, left);
    if let Ok(s) = r {
        bytes(&mut out, s);
    }
    out
}

fn number(r: Out<u64>, left: &[u8]) -> Vec<u32> {
    let mut out = start(&r, left);
    if let Ok(n) = r {
        out.push((n >> 32) as u32);
        out.push(n as u32);
    }
    out
}

fn list(r: Out<Vec<&[u8]>>, left: &[u8]) -> Vec<u32> {
    let mut out = start(&r, left);
    if let Ok(all) = r {
        slices(&mut out, &all);
    }
    out
}

fn unit(r: Out<()>, left: &[u8]) -> Vec<u32> {
    start(&r, left)
}

pub fn answer(name: &str, input: &[u8]) -> Vec<u32> {
    let mut i = input;
    match name {
        "any" => {
            let r: Out<u8> = any::<&[u8], Fe>.parse_next(&mut i);
            let n: Out<u64> = r.map(|b| b as u64);
            number(n, i)
        }
        "one_of" => {
            let r: Out<u8> = one_of(b'a'..=b'c').parse_next(&mut i);
            number(r.map(|b| b as u64), i)
        }
        "none_of" => {
            let r: Out<u8> = none_of((b'=', b',')).parse_next(&mut i);
            number(r.map(|b| b as u64), i)
        }
        "literal" => {
            let r: Out<&[u8]> = literal("ab").parse_next(&mut i);
            slice(r, i)
        }
        "take" => {
            let r: Out<&[u8]> = take(3usize).parse_next(&mut i);
            slice(r, i)
        }
        "take_while" => {
            let r: Out<&[u8]> = take_while(1.., b'0'..=b'9').parse_next(&mut i);
            slice(r, i)
        }
        "take_while_bounded" => {
            let r: Out<&[u8]> = take_while(2..=4, b'a'..=b'z').parse_next(&mut i);
            slice(r, i)
        }
        "take_till" => {
            let r: Out<&[u8]> = take_till(0.., b',').parse_next(&mut i);
            slice(r, i)
        }
        "take_until" => {
            let r: Out<&[u8]> = take_until(0.., "==").parse_next(&mut i);
            slice(r, i)
        }
        "rest" => {
            let r: Out<&[u8]> = rest::<&[u8], Fe>.parse_next(&mut i);
            slice(r, i)
        }
        "digit1" => {
            let r: Out<&[u8]> = digit1::<&[u8], Fe>.parse_next(&mut i);
            slice(r, i)
        }
        "alpha1" => {
            let r: Out<&[u8]> = alpha1::<&[u8], Fe>.parse_next(&mut i);
            slice(r, i)
        }
        "space0" => {
            let r: Out<&[u8]> = space0::<&[u8], Fe>.parse_next(&mut i);
            slice(r, i)
        }
        "multispace0" => {
            let r: Out<&[u8]> = multispace0::<&[u8], Fe>.parse_next(&mut i);
            slice(r, i)
        }
        "line_ending" => {
            let r: Out<&[u8]> = line_ending::<&[u8], Fe>.parse_next(&mut i);
            slice(r, i)
        }
        "dec_uint_u8" => {
            let r: Out<u8> = dec_uint::<&[u8], _, Fe>.parse_next(&mut i);
            number(r.map(|n| n as u64), i)
        }
        "dec_uint_u32" => {
            let r: Out<u32> = dec_uint::<&[u8], _, Fe>.parse_next(&mut i);
            number(r.map(|n| n as u64), i)
        }
        "dec_uint_u64" => {
            let r: Out<u64> = dec_uint::<&[u8], _, Fe>.parse_next(&mut i);
            number(r, i)
        }
        "dec_int_i8" => {
            let r: Out<i8> = dec_int::<&[u8], _, Fe>.parse_next(&mut i);
            number(r.map(|n| n as i64 as u64), i)
        }
        "dec_int_i32" => {
            let r: Out<i32> = dec_int::<&[u8], _, Fe>.parse_next(&mut i);
            number(r.map(|n| n as i64 as u64), i)
        }
        "hex_uint_u16" => {
            let r: Out<u16> = hex_uint::<&[u8], _, Fe>.parse_next(&mut i);
            number(r.map(|n| n as u64), i)
        }
        "alt" => {
            let r: Out<&[u8]> = alt(("ab", "a")).parse_next(&mut i);
            slice(r, i)
        }
        "alt3" => {
            let r: Out<&[u8]> = alt((digit1::<&[u8], Fe>, alpha1::<&[u8], Fe>, "-")).parse_next(&mut i);
            slice(r, i)
        }
        "opt" => {
            let r: Out<Option<&[u8]>> = opt(digit1::<&[u8], Fe>).parse_next(&mut i);
            let mut out = start(&r, i);
            if let Ok(found) = r {
                match found {
                    Some(s) => {
                        out.push(1);
                        bytes(&mut out, s);
                    }
                    None => out.push(0),
                }
            }
            out
        }
        "repeat" => {
            let r: Out<Vec<u8>> = repeat(0.., one_of(b'0'..=b'9')).parse_next(&mut i);
            let mut out = start(&r, i);
            if let Ok(all) = r {
                bytes(&mut out, &all);
            }
            out
        }
        "repeat_bounded" => {
            let r: Out<Vec<&[u8]>> = repeat(2..=3, "ab").parse_next(&mut i);
            list(r, i)
        }
        "repeat_stuck" => {
            let r: Out<usize> = repeat(0.., opt("a")).parse_next(&mut i);
            number(r.map(|n| n as u64), i)
        }
        "separated" => {
            let r: Out<Vec<&[u8]>> = separated(0.., digit1::<&[u8], Fe>, b',').parse_next(&mut i);
            list(r, i)
        }
        "separated1" => {
            let r: Out<Vec<u32>> = separated(1.., dec_uint::<&[u8], u32, Fe>, ", ").parse_next(&mut i);
            let mut out = start(&r, i);
            if let Ok(all) = r {
                for n in all {
                    out.push(n);
                }
            }
            out
        }
        "delimited" => {
            let r: Out<&[u8]> = delimited(b'(', digit1::<&[u8], Fe>, b')').parse_next(&mut i);
            slice(r, i)
        }
        "preceded" => {
            let r: Out<&[u8]> = preceded(b'-', alpha1::<&[u8], Fe>).parse_next(&mut i);
            slice(r, i)
        }
        "terminated" => {
            let r: Out<&[u8]> = terminated(alpha1::<&[u8], Fe>, b';').parse_next(&mut i);
            slice(r, i)
        }
        "separated_pair" => {
            let r: Out<(&[u8], &[u8])> = separated_pair(alpha1::<&[u8], Fe>, b'=', digit1::<&[u8], Fe>).parse_next(&mut i);
            let mut out = start(&r, i);
            if let Ok((k, v)) = r {
                slices(&mut out, &[k, v]);
            }
            out
        }
        "eof" => {
            let r: Out<&[u8]> = eof::<&[u8], Fe>.parse_next(&mut i);
            slice(r, i)
        }
        "not" => {
            let r: Out<()> = not(b'a').parse_next(&mut i);
            unit(r, i)
        }
        "peek" => {
            let r: Out<&[u8]> = peek(digit1::<&[u8], Fe>).parse_next(&mut i);
            slice(r, i)
        }
        "cut_err" => {
            let r: Out<&[u8]> = alt((preceded(b'(', cut_err(digit1::<&[u8], Fe>)), alpha1::<&[u8], Fe>)).parse_next(&mut i);
            slice(r, i)
        }
        "fail" => {
            let r: Out<u8> = fail::<&[u8], _, Fe>.parse_next(&mut i);
            number(r.map(|n| n as u64), i)
        }
        "verify" => {
            let r: Out<&[u8]> = digit1::<&[u8], Fe>.verify(|s: &&[u8]| s.len() < 3).parse_next(&mut i);
            slice(r, i)
        }
        "try_map" => {
            let r: Out<u64> = digit1::<&[u8], Fe>
                .try_map(|s: &[u8]| if s.len() < 3 { Ok(s.len() as u64) } else { Err(Long) })
                .parse_next(&mut i);
            number(r, i)
        }
        "value" => {
            let r: Out<u64> = Parser::<&[u8], &[u8], Fe>::value("a", 7u64).parse_next(&mut i);
            number(r, i)
        }
        "void" => {
            let r: Out<()> = digit1::<&[u8], Fe>.void().parse_next(&mut i);
            unit(r, i)
        }
        "map" => {
            let r: Out<u64> = digit1::<&[u8], Fe>.map(|s: &[u8]| s.len() as u64).parse_next(&mut i);
            number(r, i)
        }
        "take_both" => {
            let r: Out<&[u8]> = (alpha1::<&[u8], Fe>, digit1::<&[u8], Fe>).take().parse_next(&mut i);
            slice(r, i)
        }
        "parse" => {
            let mut out = Vec::new();
            let r: Whole<&[u8]> = digit1::<&[u8], ContextError>.parse(input);
            match r {
                Ok(s) => {
                    out.push(0);
                    bytes(&mut out, s);
                }
                Err(e) => {
                    out.push(3);
                    out.push(e.offset() as u32);
                }
            }
            out
        }
        _ => {
            let r: Whole<Vec<(&[u8], &[u8])>> = pairs(input);
            let mut out = Vec::new();
            match r {
                Ok(all) => {
                    out.push(0);
                    for (k, v) in all {
                        slices(&mut out, &[k, v]);
                    }
                }
                Err(e) => {
                    out.push(3);
                    out.push(e.offset() as u32);
                }
            }
            out
        }
    }
}
