<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">winnow-rattle</h1>

<p align="center">
  <strong>Parser combinators, each proved to do what its parts' meanings say, whatever the parts are</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/winnow-rs/winnow"><code>winnow</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20winnow%201.0.5-92%2C000%20cases-blue" alt="tested against winnow 1.0.5: 92,000 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code. The interface may change without notice.

> [!IMPORTANT]
> - **Proved:** every parser and combinator of the list below says, as one relation, what it gives on an input: a
>   value and the rest of the input, a `Backtrack` or a `Cut`, and where the input is after each. A combinator's
>   relation is made of its parts' relations, for every part. The token parsers, `digit1`, `alpha1`, `space0`,
>   `multispace0`, `line_ending`, `dec_uint`, `dec_int` and `hex_uint` say it on the bytes. `parse` gives `Ok` exactly
>   when its parser reads all of the input, and the offset of the error otherwise. Also proved: `alt` gives what its
>   first branch gives when that one matches; `repeat` ends, since each round has to read something; `separated` reads
>   back the list that was printed with the separator, and what it reads was printed so. The
>   [example](example/src/main.rt) is a parser of `key=value` pairs, proved to accept exactly the texts of its grammar
>   and to give back their pairs.
> - **Tested and not proved:** that the results are those of the crate 1.0.5, in 92,000 cases of 46 parsers.
> - **Missing:** partial (streaming) input, input with state or with locations, contexts in errors, binary and bit
>   parsers, `regex`, the macros `seq!` and `dispatch!`, `by_ref`, and an `alt` of more than three. [The
>   list](#what-is-missing).
> - **Different:** an error is only its kind and an empty `ContextError`. `try_map` drops the error of its closure.
>   The ascii parsers work on bytes, also on `&str`. [What differs](#what-differs).
> - **Limits:** what a closure does is known only from its own contract, and a parser function only from its
>   `ensures`. The laws of `alt` and `separated` ask that the parts read each printed item in one way only. The
>   proofs say nothing about time.

`winnow` builds a parser from small ones: `take_while(1.., b'0'..=b'9')` reads digits, `separated(1.., item, b',')` a
list of items, and `alt((a, b))` tries `a` and then `b`. Each parser takes `&mut` input and moves it past what it read,
or gives an error: a `Backtrack`, after which an `alt` tries its next branch, or a `Cut`, which ends the parse. This
library has the main parsers and combinators of the crate, with its names, and proves what each does, so that the
meaning of a parser you build follows from those of its parts.

```rust
use winnow::combinator::{separated, separated_pair};
use winnow::token::take_while;
use winnow::{ContextError, ParseError, Parser};

#[total]
pub fn pairs(text: &[u8]) -> Result<Vec<(&[u8], &[u8])>, ParseError<ContextError>>
    ensures { specs.Accepts (λ s. s.now) text.now result }
{
    let key = take_while(1.., (b'a'..=b'z', b'A'..=b'Z'));
    let value = take_while(1.., b'0'..=b'9');
    let pair = separated_pair(key, b'=', value);
    let mut list = separated(1.., pair, b',');
    // The proof uses that the length fits a `usize`, which this call says.
    let size = text.len();
    list.parse(text)
}
```

`Accepts` says that `pairs` gives `Ok` exactly when the text is `k1=v1,k2=v2,…` for some keys of ASCII letters and
values of digits, and then gives those pairs, and that it gives an error exactly when the text is no such thing.

| Claim | Basis |
|:--|:--|
| Each parser gives what its relation says, and each combinator what its parts' relations make of it, for every part | **Proved** |
| The rest of the input is a suffix of the input; a `Backtrack` leaves the input where the crate does | **Proved** |
| `alt` takes the first branch that matches; `repeat` ends; `separated` reads back what was printed, and only that | **Proved** |
| The key=value parser of the example accepts exactly its grammar, and gives back the pairs | **Proved** |
| No function of the library panics; no program here has undefined behaviour, for any input | **Proved** |
| It gives the same results as the Rust crate 1.0.5 in 92,000 cases | **Tested** |
| It takes between 0.6 and 1.7 times as long as the Rust crate, depending on the parser | **Measured**, on one machine |

**Related work.** Rattle's own library has no parser combinators, and
[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36) has
none either.

## Features

- **The trait `Parser`**, with `parse_next`, `parse`, `map`, `try_map`, `verify`, `value`, `void` and `take`, for the
  crate's parsers and for every `FnMut(&mut I) -> Result<O, ErrMode<E>>`.
- **Tokens:** `any`, `one_of`, `none_of`, `literal`, `take`, `take_while`, `take_till`, `take_until` and `rest`, and a
  `u8`, a `char`, a `&str` or a `&[u8]` as the parser of itself. A set of tokens is a token, a range, a test closure, or
  a pair of sets.
- **Ascii:** `digit1`, `alpha1`, `space0`, `multispace0`, `line_ending`, `dec_uint` and `hex_uint` for every unsigned
  integer, and `dec_int` for every signed one.
- **Combinators:** `alt` of two or three, `opt`, `repeat`, `separated`, `delimited`, `preceded`, `terminated`,
  `separated_pair`, a pair or a triple of parsers in sequence, `eof`, `not`, `peek`, `cut_err` and `fail`.
- **Errors:** `ErrMode` with `Backtrack` and `Cut`, `ContextError`, and `ParseError` with its `offset`.
- **Input:** `&[u8]` and `&str`, through the trait `Stream`.
- **Laws for users**, in [`winnow/lemmas`](winnow/lemmas), which the example uses.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then this block checks every proof, and runs the example, the tests and the benchmarks:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/winnow-rattle.git
cd winnow-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The same benchmark here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. Those of
this repository take some minutes more. The example prints:

```
width = 80
height = 24
"width=80,": refused at byte 8
"=80": refused at byte 0
"width=8a": refused at byte 7
"": refused at byte 0
```

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "winnow_rattle")
local_path_override(module_name = "winnow_rattle", path = "../winnow-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@winnow_rattle//winnow",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A parser's meaning is a
relation `Runs P I O E`: for a parser that is `p`, run on input that goes from `input.old` to `input.new`, the result
`r` and the parser `q` afterwards. The relations are in [`winnow/specs`](winnow/specs). This is some of it:

```
Runs P I O E = P → MutValue I → Result O (error-ErrMode E) → P → Type ℓ

-- alt: what the first gives, unless it backtracks; then the second, run from the start
Alt2 R1 R2 p input r q =
    (R1 p.0 input r q.0 × ¬ IsBacktrack r × (q.1 ≡ p.1))
    ⊎ ((mid : I) × (r1 : _) × R1 p.0 (mv input.old mid) r1 q.0 × IsBacktrack r1
      × (r2 : _) × R2 p.1 input r2 q.1 × Passes r2 r)

-- opt: the part's value; or none, after a Backtrack, with the input as it was; or the part's Cut
Opt R p input (Ok (some o)) q = R p input (Ok o) q
Opt R p input (Ok none) q =
    (mid : I) × (r1 : _) × R p (mv input.old mid) r1 q × IsBacktrack r1 × (input.new ≡ input.old)
Opt R p input (Err e) q = R p input (Err e) q × IsCut (Err e)

-- repeat: rounds that each read something, as many as the range allows
Rounds bytes R p i [] j q = (j ≡ i) × (q ≡ p)
Rounds bytes R p i (o ∷ os) j q =
    (mid : I) × (p2 : P) × R p (mv i mid) (Ok o) p2 × (length (bytes mid) ≢ length (bytes i))
    × Rounds bytes R p2 mid os j q

-- take_while: the longest run of tokens of the set, up to `most`, if it has at least `least`
TakesWhile F Cuts sb says s want least most bs (Ok x) after =
    (count : ℕ) × (rest : List ℕ) × Spans F says s want most bs count rest
    × (least ≤ most) × (least ≤ count) × Cuts bs (length bs - length rest)
    × (sb x ≡ take (length bs - length rest) bs) × (after ≡ drop (length bs - length rest) bs)
```

`Passes r2 r` says that the result is `r2` if that is a value or a `Cut`, and a `Backtrack` if it is one. `Spans` says
that the first `count` tokens are in the set and the next is not, or there is none, or `count` is `most`. `Repeats`
and `Separates` give the whole result of `repeat` and `separated` from `Rounds`, with each error and where it leaves
the input.

```mermaid
flowchart LR
    src["<b>winnow/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>winnow/specs</b><br/>a relation for each parser"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>winnow/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Parser | Promise |
|:--|:--|
| `any` | The first token and the rest, or a `Backtrack` on empty input, which it leaves |
| `one_of(set)`, `none_of(set)` | The first token if the set says yes (no), and else a `Backtrack` with the input as it was |
| `literal(l)` | The bytes of `l` if the input starts with them, and else a `Backtrack` with the input as it was |
| `take_while(range, set)`, `take_till` | The longest run in (not in) the set, up to the range's end, if it has at least its start; a range whose end is below its start gives a `Cut` |
| `take(n)` | The next `n` tokens, or a `Backtrack` with the input as it was |
| `take_until(range, l)` | All before the first `l`, if that is in the range, and else a `Backtrack` |
| `rest` | All of the input |
| `digit1`, `alpha1`, `space0`, `multispace0` | The longest run of ASCII digits, letters, spaces and tabs, or spaces, tabs, CR and LF |
| `line_ending` | `\n` or `\r\n` |
| `dec_uint` | `0`, or a digit 1–9 and the digits after it, as the number, if it fits; else a `Backtrack`, input as it was |
| `dec_int` | The same with an optional sign `+` or `-` before the digits; `0` takes no sign |
| `hex_uint` | One or more hex digits, at most as many as the type holds, leading zeros counted |
| `alt((a, b))`, `alt((a, b, c))` | The first branch that doesn't backtrack, each from the start; after all, a `Backtrack` |
| `opt(p)` | `Some` of what `p` gives, `None` with the input as it was if `p` backtracks, or `p`'s `Cut` |
| `repeat(range, p)` | Rounds of `p`, as many as it gives up to the range's end; a round that reads nothing gives a `Cut` |
| `separated(range, p, sep)` | Items of `p` with a `sep` between each two, as many as it gives up to the end of the range |
| `delimited`, `preceded`, `terminated`, `separated_pair`, `(a, b)`, `(a, b, c)` | Each part after the other, with the values that the crate keeps |
| `eof` | The empty slice at the end, and else a `Backtrack` |
| `not(p)` | `()` if `p` backtracks, a `Backtrack` if it gives a value, and `p`'s `Cut`; the input as it was |
| `peek(p)` | What `p` gives, with the input as it was |
| `cut_err(p)` | What `p` gives, with a `Backtrack` made a `Cut` |
| `fail` | A `Backtrack`, which reads nothing |
| `p.map(f)`, `p.value(v)`, `p.void()` | What `p` gives, put through `f`, replaced by a clone of `v`, or by `()` |
| `p.try_map(f)`, `p.verify(f)` | What `p` gives, if `f` takes it, and else a `Backtrack` with the input as it was |
| `p.take()` | The slice that `p` read |
| `p.parse(input)` | `Ok` of `p`'s value if `p` reads all of the input, and else a `ParseError` at the offset where `p` stopped |

Each relation says when the result is `Ok` and when it is each kind of error, and where the input is after each. A
`Backtrack` from a combinator leaves the input exactly where the crate leaves it, which is not always where it was:
an `alt` whose branches all backtrack leaves it where the last branch did, as the crate does.

[`winnow/lemmas`](winnow/lemmas) has, for any parts:

```
alt-takes-first : R1 on input gives Ok o, in one way only → Alt2 R1 R2 on input gives Ok o
rounds-bound    : Rounds of os from i to j → length os + length (bytes j) ≤ length (bytes i)
repeat-ends     : what repeat gives has fewer rounds than the input has bytes
separated-reads-back : items printed by pr, with sep between them, each read only as itself
                       → separated gives exactly those items, and the tail after them is left
separated-prints     : the item parser reads only prints of good items, the separator only sep
                       → what separated gives was printed: the input is pr x ++ sep ++ pr y ++ …
takes-run       : on &[u8], take_while gives the run of bytes that its test says yes to
byte-run        : on &[u8], a byte as a parser reads exactly that byte
```

The [example](example/proofs/Pairs.antt) uses the last four for the parser of `key=value` pairs: the first two give the
two directions of its grammar, and the last two what its parts do on bytes.

RustSec has no advisory for `winnow`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The relations and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare them with the crate's documentation, and read the contracts of the parsers that you use.
- **The contracts of what you pass in.** A combinator is proved for whatever parsers it is given, and says what it
  gives in their words. A closure is known by its contract, and a parser function by its `ensures`.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time.** Every function of the library is `#[total]`, so each call ends, but how long it
takes is not stated. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Package | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `winnow` | 1505 | 875 | 990 |

The work was in one form for every relation: a parser is a relation of the parser's state, the input before and
after, and the result, so that a combinator's relation is a few lines made of its parts'. With that, most combinators
proved by the tactic alone, and the hand proofs are about the loops. `repeat` and `separated` carry the rounds so far as
an invariant, and need the measure that each round reads something. `take_while` keeps the run it has seen, and its
`Spans` says why it stopped. The numbers were the most work: `dec_uint` and `hex_uint` fold the digits with checked
arithmetic, and the proof that the fold is the number of the digits, and that it overflows exactly when the number
doesn't fit, is an induction on the digits. The laws of `separated` are the longest proofs, by induction on the items,
and the example's proof applies them to the parts and joins the two directions.

## Design

```mermaid
flowchart LR
    tokens["<b>token</b><br/>any, one_of, take_while, literal"] --> runs["<b>Runs</b><br/>a relation for each parser"]
    ascii["<b>ascii</b><br/>digit1, dec_uint, line_ending"] --> runs
    comb["<b>combinator</b><br/>alt, repeat, separated, opt"] --> runs
    runs --> parse["<b>parse</b><br/>all input read, or the offset"]
    runs --> laws["<b>lemmas</b><br/>alt, repeat, separated"]
    laws --> example["<b>example</b><br/>accepts exactly a grammar"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class tokens,ascii,comb,runs step
    class parse,laws,example done
```

The trait `Parser` has a ghost member `runs`, the relation of its type, and `parse_next` ensures it. Each combinator is
a struct, with a model of its fields, and its `runs` is made of its parts'. The input is a `Stream`, `&[u8]` or `&str`,
seen as its bytes: its ghost `Front` says what its first token is, and `Cuts` where it may be cut, which for `&str` is
at the start of a character. `take_while` reads token by token, as the crate does on `&str`. `dec_uint`, `dec_int` and
`hex_uint` read the bytes by index and fold the digits with checked arithmetic, as the crate's `checked_mul` and
`checked_add` do. Errors are `ErrMode::Backtrack` and `ErrMode::Cut` of an error type that is a `ParserError`, here
`ContextError`.

## API

| Part | Available |
|:--|:--|
| `Parser` | `parse_next`, `parse`, `map`, `try_map`, `verify`, `value`, `void`, `take` |
| `token` | `any`, `one_of`, `none_of`, `literal`, `take`, `take_while`, `take_till`, `take_until`, `rest`, the trait `ContainsToken` |
| `ascii` | `digit1`, `alpha1`, `space0`, `multispace0`, `line_ending`, `dec_uint`, `dec_int`, `hex_uint` |
| `combinator` | `alt`, `opt`, `repeat`, `separated`, `delimited`, `preceded`, `terminated`, `separated_pair`, `eof`, `not`, `peek`, `cut_err`, `fail` |
| `error` | `ErrMode` with `Backtrack` and `Cut`, `ParserError`, `ContextError`, `ParseError`, `ModalResult` |
| `stream` | `Stream` for `&[u8]` and `&str`, `Range`, `Accumulate` for `Vec`, `()` and `usize` |

### What is missing

- Partial (streaming) input and `ErrMode::Incomplete`, and the input types with state or locations: `Partial`,
  `Stateful`, `LocatingSlice` and `TokenSlice`.
- Contexts: `context`, `StrContext` and `ContextError::context`. An error here says only its kind.
- The binary and bit parsers of `binary` and `binary::bits`, and `regex`.
- The macros `seq!`, `dispatch!` and `trace`, and `by_ref`.
- `alt` of four or more, `repeat_till`, `fold_repeat`, `separated_foldl1`, `permutation`, `empty`, `success`,
  `todo`, the other parsers of `ascii` (`digit0`, `alphanumeric1`, `float`, `escaped`…) and of `token`
  (`literal` with `Caseless`, `take_until` of a set).

### What differs

- An error is only its kind: `ContextError` has no contexts, and `ParseError` keeps the offset and that error.
- `try_map` drops the error that its closure gives, where the crate keeps it as the cause.
- `verify` takes an `FnMut(&O) -> bool`. The crate also lets it look at a borrowed form of the value.
- The ascii parsers look at bytes, also on `&str`, where the crate looks at characters. For ASCII the result is the
  same, and a non-ASCII character is in none of the classes in either.
- A `&[u8]` literal may be used on `&str` input, and then has to end at the start of a character.
- An accumulator of `usize` counts up to `usize::MAX`, and a range with no end means at most `usize::MAX` rounds or
  tokens.
- There is no `Incomplete`: the input is always complete.
- `repeat` gives a `Cut` for a round that reads nothing, in debug builds too. The crate has a debug
  assertion there, and gives the same `Cut` in a release build.

## Use it with an AI model

[`skills/winnow-rattle`](skills/winnow-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each parser
promises, and how to use the laws in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/winnow-rattle
/plugin install winnow-rattle@winnow-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/winnow-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Parse a list of `u32` joined by `,` with `separated` and `dec_uint`, and prove that it gives back a list that was
> printed that way.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`winnow/src`](winnow/src) | The code, with its contracts |
| [`winnow/specs`](winnow/specs) | The relation of each parser |
| [`winnow/proofs`](winnow/proofs) | The proofs |
| [`winnow/lemmas`](winnow/lemmas) | The laws for users |
| [`example`](example) | The key=value parser with its contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 92,000 cases, and compares each with what the Rust crate 1.0.5 gives. They are 2,000
random inputs for each of 46 parsers, both with the same [file](tests/vector_test/src/cases.rs) of parsers: each token
and ascii parser, `dec_uint` and `dec_int` of several sizes, each combinator around small parts, the methods, `parse`,
and the key=value parser of the example. The inputs are up to 8 bytes from a set of digits, letters, the bytes that the
parsers look for and white space, with one round in eight up to 30, for the overflows of the numbers. Half of the
inputs of the key=value parser are of its grammar, a third of those with one byte put in. The answer is the kind of
the result, the length of the input that is left, and the value. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>27 planted bugs, and the build refused each</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Function | Bug | Refused by |
|:--|:--|:--|
| `rest` | Always gives a `Backtrack`, the bug that always gives an error | `returns` |
| `any` | Gives a `Cut` on empty input | `returns` |
| `one_of` | Takes the tokens outside its set | `returns-then-contains_token-want` |
| `literal` | Gives a `Cut` when it doesn't match | `returns` |
| `take_while` | Wants one token more than its least | `returns-then-not-is_cut` |
| `take_until` | Keeps the input where it failed | A proof fails over the input |
| `digit1` | Takes letters | A proof fails over the set |
| `line_ending` | Wants LF CR for CR LF | `returns` |
| `dec_uint` | Reads leading zeros | `returns-in-None-2` |
| `hex_uint` | Takes one digit too many | `returns` |
| `dec_int` | Takes `+` as the minus sign | `returns-in-None-3` |
| `alt` | Runs its second branch where the first stopped | A proof fails over the input |
| `opt` | Gives a `Backtrack` for its part's `Cut` | A proof fails over the result |
| `repeat` | Stops a round early | A proof fails over the count |
| `separated` | Counts its items from 0, not 1 | A proof fails over the count |
| `preceded` | Skips its first parser | `returns` |
| `terminated` | Skips its second parser | `returns` |
| `delimited` | Skips its third parser | `returns` |
| `separated_pair` | Skips its separator | `returns` |
| `not` | Gives a `Cut` when its parser matches | `returns` |
| `peek` | Leaves the input where its parser stopped | `returns` |
| `eof` | Accepts one byte left | `returns` |
| `ErrMode::cut`, which `cut_err` uses | Leaves a `Backtrack` as it is | `returns` |
| `verify` | Keeps what its test refuses | `returns` |
| `try_map` | Keeps the input where its part stopped | `returns` |
| `take` | Gives the empty slice | `returns` |
| `parse` | Gives the length that is left as the offset of an error | A proof fails over the offset |

Nine more were refused but are not counted here, since the build refused them for another reason: a precondition of a
call, a proof that names a step that the bug took away, or code that doesn't compile. Some proofs name the steps of the
code, so a build also refuses a change there that does no harm. Each bug was therefore read against its contract too,
and breaks it. `map`, `value` and `void` have none that counts: their types leave a body little else to do, and the
bug tried in `map` didn't compile.

</details>

## Benchmarks

The lower the better. Each case runs on about a megabyte of input. `Rust` is `winnow` 1.0.5, compiled by rustc 1.97
with LTO. Rattle always uses AVX2, and the last column lets Rust do that too.

| Case | This port | Rust | Rust, AVX2 |
|:--|--:|--:|--:|
| `digit1` on 1 MiB of digits | 650.7 µs | 374.0 µs | 352.4 µs |
| `separated` of `dec_uint::<u64>`, by `,` | 2453.8 µs | 4222.9 µs | 4063.8 µs |
| `separated` of `hex_uint::<u32>`, by `,` | 8555.8 µs | 9156.8 µs | 8982.6 µs |
| `repeat` of `preceded(multispace0, alpha1)` | 3746.4 µs | 2403.2 µs | 2230.6 µs |
| `repeat` of `alt(("ab", "cd"))` | 2252.9 µs | 2888.9 µs | 2894.2 µs |
| `take_until` of `==` | 688.6 µs | 488.8 µs | 484.1 µs |
| the key=value parser of the example | 2392.5 µs | 2498.4 µs | 2424.8 µs |

The best of three runs, on one x86-64 machine with AVX2, with the commands of the [quickstart](#quickstart). On
`&[u8]`, the crate's `take_while` finds the end of a run with `position` over the slice, and this port takes one token
at a time through `Stream::next_token`, as both do on `&str`.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `winnow` there.

### How do I prove what my own parser accepts?

Write its grammar as a definition, and use the laws: `separated-reads-back` for a text of the grammar, and
`separated-prints` for what the parser accepts. They need what each part does, which `takes-run` and `byte-run` give
on bytes. [`example/proofs/Pairs.antt`](example/proofs/Pairs.antt) does it for the key=value parser, from the fact
that `parse` ensures to the contract.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the relations in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //winnow:winnow.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/winnow-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

winnow-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`winnow`](https://github.com/winnow-rs/winnow) by the winnow contributors, which began as a fork
of [`nom`](https://github.com/rust-bakery/nom) and is under the MIT license. Its authors have no part in this library.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
