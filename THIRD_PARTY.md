# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `winnow`

[`winnow`](https://github.com/winnow-rs/winnow) 1.0.5 is by the winnow contributors, under the [MIT
license](licenses/winnow/LICENSE-MIT). The names of the traits, functions and types in `winnow/src` are the crate's,
and so are where each parser leaves the input after an error and the order in which `dec_uint`, `dec_int` and
`hex_uint` take their digits. The code is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo`
downloads it. No copy of it is in this repository.

## The frame of the repository

The frame of `example`, `tests` and `bench`, and of the pages, follows other ports by the same author, such as
[itertools-rattle](https://github.com/jiayaoqijia/itertools-rattle), under GPL-3.0.

## The random numbers of the tests

`tests/oracle/src/main.rs` has an xorshift generator, by George Marsaglia, and `bench/src/times.rs` a linear
congruential one with the constants of Donald Knuth's MMIX. Both are well known and free of terms.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
