---
name: winnow-rattle
description: "Use winnow-rattle, the parser combinators of the Rust crate winnow 1.0.5 with proofs for Rattle. Use when Rattle code (.rt files) parses text or bytes with `Parser`, `parse_next`, `parse`, `map`, `try_map`, `verify`, `value`, `take`, `any`, `one_of`, `none_of`, `literal`, `take_while`, `take_till`, `take_until`, `digit1`, `alpha1`, `space0`, `multispace0`, `line_ending`, `dec_uint`, `dec_int`, `hex_uint`, `alt`, `opt`, `repeat`, `separated`, `delimited`, `preceded`, `terminated`, `separated_pair`, `eof`, `not`, `peek`, `cut_err` or `fail`, when porting Rust code that uses the `winnow` crate, or when a proof has to say what a parser accepts, for example that it accepts exactly the texts of a grammar. For research only."
license: GPL-3.0-only
---

# winnow-rattle

The main parsers and combinators of the Rust crate `winnow` 1.0.5, with its names, on `&[u8]` and `&str`. Each is
proved to give what a relation says: a value and the rest of the input, a `Backtrack` or a `Cut`, and where the input
is after each. A combinator's relation is made of its parts', whatever they are.

It is research code, not audited. Don't use it in production.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `winnow-rattle`. If there is none, clone `https://github.com/jiayaoqijia/winnow-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "winnow_rattle")
   local_path_override(module_name = "winnow_rattle", path = "../winnow-rattle")
   ```

3. Add `"@winnow_rattle//winnow"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build checks it.

## Call it

```rattle
use winnow::ascii::{alpha1, dec_uint, digit1};
use winnow::combinator::{alt, cut_err, opt, preceded, repeat, separated, separated_pair};
use winnow::error::{ContextError, ErrMode};
use winnow::token::take_while;
use winnow::{ParseError, Parser};

type Out<O> = Result<O, ErrMode<ContextError>>;

let mut i: &[u8] = text;
let r: Out<&[u8]> = take_while(1.., b'0'..=b'9').parse_next(&mut i);       // i moves past the digits
let r: Out<Vec<&[u8]>> = separated(0.., digit1::<&[u8], ContextError>, b',').parse_next(&mut i);
let r: Out<u32> = dec_uint::<&[u8], u32, ContextError>.parse_next(&mut i);  // Backtrack on overflow
let r: Out<&[u8]> = alt((preceded(b'(', cut_err(digit1::<&[u8], ContextError>)), alpha1::<&[u8], ContextError>))
    .parse_next(&mut i);
let r: Out<usize> = repeat(0.., alt(("ab", "cd"))).parse_next(&mut i);      // counts the rounds
let key = take_while(1.., (b'a'..=b'z', b'A'..=b'Z'));
let value = take_while(1.., b'0'..=b'9');
let mut list = separated(1.., separated_pair(key, b'=', value), b',');
let all: Result<Vec<(&[u8], &[u8])>, ParseError<ContextError>> = list.parse(text);
```

These lines are from `example`, `tests/vector_test/src/cases.rs` and `bench/src/work.rs`.

- Name a parser function's types when it is a part: `digit1::<&[u8], ContextError>`. Rattle infers less than Rust.
- A parser function's error type is the inner `E`, and it gives `Result<O, ErrMode<E>>`. In the crate it is `ErrMode<E>`.
- A closure passed to `map`, `try_map` or `verify` is known by its contract. One with none promises nothing about its
  result, so the combinator's contract says only that it came from the closure.
- `repeat` gives a `Cut` for a round that reads nothing.
- Missing: partial input, `Stateful`, `LocatingSlice`, contexts, `binary`, `regex`, `seq!`, `dispatch!`, `by_ref`,
  `alt` of four or more.

## Prove with it

Each parser type's `Parser::runs` is its relation, of type `Runs P I O E`: the parser before, the input as a `MutValue`
(`old`, `new`), the result, and the parser after. `parse_next` ensures `runs self.old input result self.new`, and
`parse` ensures `Parses`: `Ok` exactly when the parser read all of the input, else a `ParseError` with the offset.

| Word, in `Rattle.winnow.specs` | Meaning |
|:--|:--|
| `Alt2`, `Alt3`, `Opt`, `Not`, `Peek`, `CutErr` | What the combinator gives, from its parts' relations |
| `Seq2`, `Seq3`, `Preceded`, `Terminated`, `Delimited`, `SeparatedPair` | Parts one after the other |
| `Repeats`, `Rounds`, `Separates`, `SepRounds` | `repeat` and `separated`, by the rounds that each read something |
| `OneOf`, `Lit`, `TakesWhile`, `TakesUntil`, `Rest`, `Eof`, `Any` | The token parsers, on the bytes |
| `DecUint`, `DecInt`, `HexUint`, `LineEnd`, `InClass` | The ascii parsers |
| `IsBacktrack`, `IsCut`, `Passes` | The kinds of error |
| `Pure`, `Plain` | A relation on bytes, made one on the input |

The laws, in `Rattle.winnow.specs.Lemmas.Laws` and `.Bytes`:

```
alt-takes-first        : the first branch gives Ok o, in one way only → alt gives Ok o
rounds-bound, repeat-ends : the rounds of repeat are fewer than the bytes of the input
separated-reads-back   : a text printed by pr and sep, each item read only as itself → those items, and the tail left
separated-prints       : the parts read only prints of good items and sep → the input was printed so
takes-run              : on &[u8], take_while gives the run of bytes that its test says yes to
byte-run               : on &[u8], a byte as a parser reads exactly that byte
```

`example/proofs/Pairs.antt` proves with these that a parser of `key=value` pairs accepts exactly its grammar. Start
from its `pairs-accept`: it takes the fact that `parse` ensures, and what each part does on bytes.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
