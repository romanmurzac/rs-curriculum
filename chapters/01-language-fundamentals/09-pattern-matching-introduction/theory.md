# Pattern matching introduction

## Introduction

A pattern describes the shape of a value and can bind names to the parts that match. Rust uses that description in `let`, in function parameters, in `for`, and in control-flow forms such as `match`, `if let`, `while let`, and `let-else`. Matching a pattern checks literals, ranges, and structure. Destructuring then takes a tuple, an array, a slice, or an `Option` apart so the program can use the inner values.

This subchapter covers basic patterns, destructuring, and `match`. Chapter 01.04 introduced tuples, arrays, and slices, including field access such as `record.0`. Chapter 01.05 introduced string literals and `as_str`. Chapter 01.07 introduced `match` as a control-flow expression with literal, `_`, `|`, and range patterns, and introduced `if let`, `while let`, and `let-else`. Chapter 01.08 introduced functions and tuple returns such as `split_count`. Growable collections, including `Vec`, are taught in 01.10. Structs and struct patterns are taught in Chapter 03. Custom enums other than the `Option` values already used from `get` are taught in Chapter 03. Exhaustive matching, guards, and `matches!` return in Chapter 03 after those types exist. Ownership of moved destructured fields is taught in Chapter 02. This subchapter uses `Option` as `Some` and `None` from `get` and related calls.

Chapter 01.07 chose a `match` arm with a literal or `_`. This subchapter uses the same `match` to take a value apart, bind its pieces, and handle every remaining shape.

## Core theory

### What a pattern does

A pattern tests a value and, when the test succeeds, can bind names to parts of that value. The value being tested is called the scrutinee. The language needs patterns because compound values hide useful pieces inside a tuple, an array, a slice, or an `Option`. A pattern names those pieces in the same place that the shape is checked.

```rust
let record = (42u32, true);
let (count, ready) = record;
```

`let` is already a pattern. `let count = 42;` matches any `u32` and binds it to `count`. A tuple pattern such as `(count, ready)` matches a two-field tuple and binds both fields.

Patterns appear in:

- `let` declarations
- function parameters
- `for` loops
- `match` expressions
- `if let`, `while let`, and `let-else`

The control-flow keywords themselves were taught in 01.07. This subchapter focuses on the patterns those forms test.

The compiler checks a pattern against the type of the scrutinee. A pattern whose shape or types cannot apply to that value is rejected. A reader who writes a pattern for the wrong type should expect a type error before the program runs.

### Irrefutable patterns

An irrefutable pattern matches every value of its type. A name, `_`, a tuple of irrefutable fields, and an array pattern of the exact array length are irrefutable. The language needs this category because some places have one path: after `let`, after a function parameter is bound, and during a `for` iteration, the program continues with the bound names.

`let`, function parameters, and `for` require an irrefutable pattern, because those places have no second path when the pattern fails.

```rust
let count = 42u32;
let (records, ready) = (count, true);
```

Both bindings succeed for every value of those types. The compiler accepts them because the patterns cannot fail.

### Refutable patterns

A refutable pattern can fail. `Some(value)`, a literal such as `0`, and a range such as `1..=10` are refutable. The language needs this category because some values have more than one shape. `Option` can be `Some` or `None`. An integer can be `0` or another number.

`match`, `if let`, `while let`, and `let-else` accept refutable patterns, because each form has a way to continue when a pattern fails.

```rust
let found = Some(20);
let Some(value) = found else {
    return;
};
```

`let Some(value) = found;` is `E0005`. The pattern is refutable: `None` is uncovered. The compiler suggests `let...else`. After a successful `let-else`, `value` remains in the surrounding scope.

A reader who writes a refutable `let` without `else` should expect `E0005`. The repair is `match`, `if let`, or `let-else`.

### Literal patterns

A literal pattern matches one concrete value: `0`, `true`, `'R'`, or `"daily-load"`. The language needs literal patterns so that a `match` arm can name a specific count, flag, character, or label.

```rust
let status = match records {
    0 => "empty",
    _ => "ready",
};
```

When `records` is `0`, the first arm matches. Every other integer reaches `_`.

A string literal pattern has type `&str`. Matching a `&str` such as a string literal, or `label.as_str()` from a `String`, works. Matching a `String` against `"daily-load"` is `E0308`. The compiler suggests `label.as_str()`. A reader who matches a `String` against a string literal should expect `E0308`.

### Name patterns and `_`

A name pattern matches any value of that type and binds the name. Inside `match`, `if let`, or `while let`, that name starts a new scope and can shadow an outer binding of the same name. The language needs name patterns so that an arm can use the matched value.

```rust
let y = 10;
match Some(5) {
    Some(y) => println!("inner {y}"),
    None => println!("none"),
}
println!("outer {y}");
```

This prints `inner 5` and then `outer 10`. The `y` inside the arm is a new binding.

`_` matches any value and binds nothing. It is the usual last arm when remaining values share one action. A name such as `other` also matches remaining values and binds them.

The compiler checks that a bound name is used, and it warns when a name binding is unused. `_` produces no such warning, because it binds nothing.

### `|` patterns

`|` joins patterns in one arm. `1 | 2` matches `1` or `2`. The language needs `|` so that several shapes that share one action can share one arm.

```rust
let label = match records {
    1 | 2 => "small",
    _ => "other",
};
```

Every alternative in an or-pattern must bind the same names. `Some(y) | None` is `E0408`, because `y` is missing from the `None` side. A reader who binds a name on one side of `|` should expect `E0408`. Split the arm, or bind the name on both sides.

### Range patterns

A range pattern matches values inside a span. `3..=19` includes both ends. `0..3` includes `0`, `1`, and `2`, and excludes `3`. The language needs range patterns so that a band of counts can share one arm without listing every integer.

```rust
let label = match records {
    0 => "empty",
    1 | 2 => "small",
    3..=19 => "batch",
    _ => "large",
};
```

Arms are tried in order. A catch-all arm belongs last. An arm that no value can reach, such as `2` after `_`, compiles with an `unreachable_patterns` warning.

A reader who writes `0..5` and expects `5` to match should remember that a half-open range pattern excludes the end. Use `0..=4` or `0..5` according to the span that is meant.

### Tuple destructuring

A tuple pattern lists one pattern per field, in field order. Field access `record.0` remains available from 01.04. Destructuring binds those fields in one step. The language needs tuple patterns so that a pair returned by a function, or a record kept as a tuple, can be unpacked without numbered field access.

```rust
let record = (42u32, true);
let (count, ready) = record;
println!("{count} {ready}");
```

When the tuple fields implement `Copy`, the original tuple remains usable after destructuring. Ownership of moved fields is taught in Chapter 02.

The pattern must have the same number of fields as the tuple. `let (x, y) = (1, 2, 3);` is `E0308`. A reader who destructures a three-field tuple with a two-field pattern should expect `E0308`.

`..` ignores the remaining tuple fields. `let (first, ..) = (10, 20, 30);` binds `first` to `10`.

### Tuple patterns in function parameters and returns

A function can destructure a tuple parameter:

```rust
fn show((count, ready): (u32, bool)) {
    println!("{count} {ready}");
}
```

A call still passes one tuple argument: `show((42, true));`. A function that returns a tuple can be destructured at the call: `let (batches, leftover) = split_count(250, 100);`.

`match` can inspect tuple fields and bind the rest:

```rust
let label = match record {
    (0, _) => "empty",
    (_, false) => "stopped",
    (count, true) => {
        println!("count {count}");
        "ready"
    }
};
```

The compiler checks that the parameter pattern is irrefutable and that its types match the parameter type. A tuple parameter pattern with the wrong field count is a type error at the definition.

### Array destructuring

An array pattern lists one pattern per element. `let [a, b, c] = [10, 20, 30];` binds the three elements. The language needs array patterns because an array has a compile-time length, and a pattern can require that length.

A shorter pattern such as `let [a, b] = [10, 20, 30];` is `E0527`. A reader who destructures a three-element array with a two-element pattern should expect `E0527`. `..` can accept extra elements when every remaining piece is irrefutable.

### Slice destructuring

A slice has a runtime length, so a slice match needs either an exact length arm plus a catch-all, or a rest pattern. The language needs slice patterns because a function that takes `&[u32]` cannot know the length from the type.

```rust
fn describe(counts: &[u32]) -> &'static str {
    match counts {
        [] => "empty",
        [_only] => "one",
        [first, rest @ ..] => {
            println!("first {first} rest {}", rest.len());
            "many"
        }
    }
}
```

`..` matches zero or more remaining elements. It may appear once in a slice pattern. `[first, .., .., last]` fails to compile. `first` and `last` can both appear: `[first, .., last]`.

`rest @ ..` binds the unmatched middle as a slice. Matching an array by reference, `match &counts`, also yields a slice rest.

A `let` pattern can destructure an array with a rest when every remaining piece is irrefutable:

```rust
let [first, rest @ ..] = [10, 20, 30];
```

`first` is `10`. `rest` has length `2`.

A `match` on a slice must cover every possible length. Omitting a remaining length is `E0004`. A reader who writes a second `..` in one slice pattern should expect the compiler to reject the pattern.

### `Option` patterns

`get` returns `Option<&T>`. `copied` produces `Option<T>` when `T` implements `Copy`. `Some(value)` binds the contained value. `None` matches the empty case. The language needs `Option` patterns so that a missing index can be handled as a shape, with the present value bound when it exists.

```rust
match counts.get(1).copied() {
    Some(value) => println!("{value}"),
    None => println!("missing"),
}
```

A `match` on `Option` must cover both variants. Omitting `None` is `E0004`. `if let Some(value) = found` handles the success case. `let Some(value) = found else { ... }` binds `value` or takes the diverging `else` path.

A nested pattern can destructure the inner value: `if let Some((count, ready)) = found`.

A reader who omits `None` from a `match` on `Option` should expect `E0004`.

### Ignoring values

`_` ignores one value or one field. `(count, _)` binds the first tuple field and ignores the second. The language needs `_` so that a program can keep the fields it uses and skip the fields it does not need.

A name that starts with `_`, such as `_ready`, still binds the value and silences the unused-variable warning. `_` binds nothing.

`..` ignores every remaining field or element. Use `_` for one position and `..` for the rest.

A reader who writes `_ready` and then expects the value to be unbound should remember that `_ready` still binds the value.

### `@` bindings

`@` binds a name and tests a nested pattern at the same time. The language needs `@` so that an arm can accept a range and still use the actual value in the arm body.

```rust
let size = 12u32;
match size {
    n @ 1..=10 => println!("small {n}"),
    n @ 11..=20 => println!("medium {n}"),
    n => println!("other {n}"),
}
```

`n @ 11..=20` checks the range and still gives the arm the actual value `12`. A range pattern such as `11..=20` matches the same values and binds no name for the matched number.

The compiler checks that the name bound by `@` has the type of the matched value, and that the nested pattern can apply to that type.

### Patterns in `for`

A `for` pattern must be irrefutable. A tuple pattern is the usual way to read `enumerate`:

```rust
let counts = [10, 20, 30];
for (index, value) in counts.iter().enumerate() {
    println!("{index} {value}");
}
```

Each item is a `(usize, &u32)` pair. The pattern `(index, value)` binds both parts. The language needs this form because `for` has no second path when a pattern fails.

The compiler rejects a refutable pattern in `for`. A `for` pattern such as `Some(value)` is rejected because that pattern can fail.

## Syntax and semantics

A pattern is checked against the type of the scrutinee, then evaluated. An irrefutable `let` binds immediately. A `match` tries arms in order, runs the first matching arm, and requires every possible value to be covered.

```rust
let record = (42u32, true);
let (count, ready) = record;

let label = match count {
    0 => "empty",
    n @ 1..=99 => {
        println!("count {n}");
        "ready"
    }
    _ => "large",
};
```

The compiler rejects a tuple pattern with the wrong field count with `E0308`. It rejects an array pattern with the wrong length with `E0527`. It rejects a refutable pattern in `let` with `E0005`. It rejects a non-exhaustive `match` with `E0004`. It rejects an or-pattern whose alternatives bind different names with `E0408`. It rejects a `String` matched against a string literal with `E0308`. It rejects a second `..` in one slice pattern. It warns when a later arm cannot be reached.

Useful commands while studying patterns:

```console
cargo fmt
cargo check
cargo run
```

Destructure a tuple with the wrong number of fields, write `let Some(value) = found;`, omit `None` from a `match` on `Option`, or match a `String` against `"daily-load"`, then read the compiler result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) destructures a tuple with `let` and prints the bound fields.
- [`02-progressive.rs`](examples/02-progressive.rs) combines tuple and array destructuring, `match` on `Option` and slices, range and `@` patterns, and a `for` tuple pattern with the types and control flow from 01.04 through 01.08.
- [`03-engineering.rs`](examples/03-engineering.rs) classifies a job record, walks a batch of sizes, and reports a missing size from `get`.

Read the theory first, then compile and run each example. Destructure a tuple with the wrong arity, use a refutable `let` pattern, omit a `match` arm, or match a `String` against a string literal, and read the result.

## Common mistakes

- **Using a refutable pattern in `let`.** `let Some(value) = found;` is `E0005`. Use `match`, `if let`, or `let-else`.
- **Destructuring a tuple with the wrong number of fields.** The pattern must name every field, or use `..` for the rest.
- **Destructuring an array with the wrong length.** An array pattern must match the array length, or use `..` for extra elements.
- **Forgetting a `match` arm.** `Option` needs both `Some` and `None`. A slice match needs a catch-all when the length is not known. `E0004` names the uncovered cases.
- **Putting `_` before other arms.** Patterns are tried in order. A catch-all arm belongs last.
- **Binding a name in only one side of `|`.** Every alternative must bind the same names. Split the arm, or bind the name on both sides.
- **Matching a `String` against a string literal.** Match `label.as_str()`, or match a `&str` such as a literal or a `&String` coerced by the call site.
- **Using `_name` when the goal is to ignore without binding.** `_` binds nothing. `_name` still binds the value.
- **Writing `..` twice in one slice or tuple pattern.** One rest pattern is allowed.
- **Expecting a range pattern such as `0..5` to include the end.** Half-open range patterns exclude the end. Use `0..=4` or `0..5` according to the span you mean.

## Engineering applications

Patterns show up in ordinary program data:

- A record tuple is unpacked into a count and a ready flag.
- A function parameter destructures a pair supplied by the caller.
- A batch function matches an empty slice, a one-element slice, and a longer slice.
- `get` is handled with `match`, `if let`, or `let-else`.
- A size is classified with a range pattern, and `@` keeps the size for the message.
- A job name is matched as a `&str` after `as_str` when the name is stored in a `String`.
- `for (index, value)` walks a batch and keeps the position.

Chapter 01.09 of `rs-runframe` matches a simple startup status. That step produces tag `v1.9.0`. The program matches that status and prints a result of the match.

## Summary

- A pattern tests the shape of a value and can bind names to matching parts. Patterns appear in `let`, function parameters, `for`, `match`, `if let`, `while let`, and `let-else`.
- `let`, parameters, and `for` need an irrefutable pattern. A refutable pattern belongs in `match`, `if let`, `while let`, or `let-else`.
- Literal, `|`, range, `_`, and name patterns choose an arm. `@` binds a name and tests a nested pattern together.
- Tuple, array, and slice patterns destructure compound values. `..` ignores the remaining fields or elements, once per pattern.
- `Some` and `None` match an `Option`. A `match` on `Option` must cover both variants.
- A string literal pattern matches `&str`. A `String` is matched through `as_str`.
