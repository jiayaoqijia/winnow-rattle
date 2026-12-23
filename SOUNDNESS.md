# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each parser gives what its relation says**, where [`winnow/specs`](winnow/specs) has the relations. A relation is of
type `Runs P I O E`: the parser before, the input before and after, the result, and the parser after. It says when the
result is a value, when it is a `Backtrack` and when a `Cut`, and where the input is after each.

- The token parsers `any`, `one_of`, `none_of`, `literal`, `take`, `take_while`, `take_till`, `take_until` and
  `rest`, and a `u8`, a `char`, a `&str` or a `&[u8]` as a parser, say it on the bytes of the input, through the
  input's `Front` (what its first token is) and `Cuts` (where it may be cut).
- `digit1`, `alpha1`, `space0`, `multispace0` and `line_ending` say which bytes they take. `dec_uint`, `dec_int` and
  `hex_uint` say the number that the digits stand for, when it fits the type, and that they backtrack, with the input
  as it was, when it doesn't.
- The combinators `alt`, `opt`, `repeat`, `separated`, `delimited`, `preceded`, `terminated`, `separated_pair`, the
  pair and the triple, `not`, `peek` and `cut_err`, and the methods `map`, `try_map`, `verify`, `value`, `void` and
  `take`, say what they give in terms of their parts' relations, whatever the parts are.
- `parse` gives `Ok` exactly when its parser gives a value and reads all of the input, and otherwise a `ParseError`
  whose offset is the length of what the parser read.

**Laws about the relations**, in [`winnow/lemmas`](winnow/lemmas): `alt` gives what its first branch gives when that
one matches in one way only; the rounds of `repeat` are fewer than the bytes of the input, so `repeat` ends; on a text
printed as items with a separator between them, `separated` gives back the items, if each part reads a printed item in
one way only; and what `separated` accepts was printed so, if the parts read only printed items. On `&[u8]`,
`take_while` gives the run of bytes that its test says yes to, and a byte as a parser reads exactly that byte.

**The example's parser accepts exactly its grammar.** [`example/src/main.rt`](example/src/main.rt) parses pairs
`key=value` joined by `,`, and its contract `Accepts` says that it gives `Ok` exactly when the text is the print of such
pairs, with keys of ASCII letters and values of digits, and then gives those pairs.

**Every function of the library is `#[total]`**: each call ends, for every input, and none panics.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved, or not here

| Question | What there is instead |
|:--|:--|
| How long does a parse take? | Not proved. Each call ends, and the [benchmarks](README.md#benchmarks) measure some |
| Does it behave as the Rust crate does? | The results are the same in 92,000 cases. The contracts say nothing of the crate |
| What does a closure do? | What its contract says. One without a contract promises nothing about its result |
| What does an error say? | Only its kind and, from `parse`, its offset. `ContextError` holds nothing |
| Is the relation what the crate's documentation says? | That is for a reader to judge. The relations are short, and the tests compare the results |
| Does a law hold for parts that read a text in two ways? | Not stated. The laws ask that each part read a printed item in one way only |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## Where the relations depart from the crate

- **There is no `Incomplete`.** The input is always complete.
- **`repeat` gives a `Cut` for a round that reads nothing,** in debug builds too, where the crate has an
  assertion.
- **The ascii parsers look at bytes**, also on `&str`. For ASCII input the result is the crate's.
- **A range with no end means at most `usize::MAX`** rounds or tokens.

## What the proofs rest on

- **The relations and the contracts.** A proof shows that the code does what they say, not that they say what you
  want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library, among them those of
  slices, `str`, `Vec` and the checked arithmetic of the integers.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.
