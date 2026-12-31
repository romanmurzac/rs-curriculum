# Control flow

## Introduction

Control flow chooses which code runs and how many times it runs. In Rust, `if`, `match`, and loops are expressions: each one produces a value, and some of them also repeat a block. A condition is a `bool`. A `match` chooses an arm by pattern. A loop repeats until a condition fails, an iterator ends, or `break` leaves the loop.

This subchapter covers `if`, `else`, loops, `while`, `for`, loop labels, `break`, `continue`, returning values from `loop`, `if let`, `while let`, `let-else`, and `match` as expressions. Chapter 01.03 introduced `bool` and noted that `if` and `while` require a `bool`. Chapter 01.04 introduced ranges and array indexing. Chapter 01.05 introduced `chars` and `bytes`. Chapter 01.06 introduced comparisons and logical operators that produce a `bool`. Functions are taught in 01.08. Pattern matching, including richer patterns and destructuring, is taught in 01.09. Growable collections, including `Vec`, are taught in 01.10. Ownership of values moved by a `for` loop is taught in Chapter 02. `Option` and `Result` as error-handling types are taught in Chapter 03. This subchapter uses `Option` only as the `Some` and `None` results already returned by `get` and `chars().nth`.

Chapter 01.06 produced a `bool` such as `records == 42`. This subchapter uses that `bool` to choose a branch, repeat work, and produce a value from `if`, `match`, or `loop`.

## Core theory

### `if` expressions

An `if` expression evaluates a condition. When the condition is `true`, the first block runs. An optional `else` block runs when the condition is `false`.

```rust
let number = 3;
if number < 5 {
    println!("below five");
} else {
    println!("five or above");
}
```

The condition must be a `bool`. `if number` does not compile when `number` is an integer. The compiler reports `E0308`: expected `bool`, found integer. Write a comparison, such as `number != 0`.

Parentheses around the condition are optional. The block braces are required.

`else if` adds another condition. The first `true` condition wins. Later conditions stay unevaluated after a match.

```rust
if number % 4 == 0 {
    println!("divisible by 4");
} else if number % 2 == 0 {
    println!("divisible by 2");
} else {
    println!("odd");
}
```

### `if` as an expression

Because `if` is an expression, it can produce a value:

```rust
let label = if number < 5 { "small" } else { "large" };
```

Both arms must produce the same type. `if condition { 5 } else { "six" }` is `E0308`. An `if` used as a value needs an `else`. Without `else`, a false condition produces `()`. The compiler reports `E0317`.

An `if` without `else` that is used only for its effect has type `()`.

Edition 2024 allows a chain of conditions separated by `&&`, including `let` matches mixed with boolean tests:

```rust
if let Some(value) = found && *value > 10 {
    println!("{value}");
}
```

Each operand is evaluated from left to right until one fails. `||` next to a `let` condition needs parentheses.

### `loop`

`loop` repeats its body until `break` leaves the loop.

```rust
let mut count = 0;
loop {
    count += 1;
    if count == 3 {
        break;
    }
}
```

`continue` skips the rest of the current iteration and starts the next one.

A `loop` can return a value. `break value` leaves the loop and produces that value:

```rust
let mut counter = 0;
let result = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2;
    }
};
```

`result` is `20`. `while` and `for` produce `()`. `break 5` inside `while` is rejected with `E0571`. Only `loop` and a labeled block can `break` with a value.

`break` and `continue` belong inside a loop. `break` outside a loop is `E0268`.

`return` leaves the current function. Functions are taught in 01.08. Inside a loop, `break` leaves the loop, and `return` leaves the function.

### Loop labels

A nested loop can name an outer loop with a label. The label starts with a quote: `'outer`.

```rust
let mut found = 0;
'outer: for row in 0..3 {
    for col in 0..3 {
        if row + col == 3 {
            found = row * 10 + col;
            break 'outer;
        }
    }
}
```

Unlabeled `break` and `continue` apply to the innermost loop. `break 'outer` leaves the labeled outer loop. `continue 'outer` starts the next iteration of that outer loop.

### `while`

`while` repeats a block while a condition remains `true`:

```rust
let mut remaining = 3;
while remaining != 0 {
    remaining -= 1;
}
```

The condition is checked before each iteration. When it becomes `false`, execution continues after the loop. The condition must be a `bool`. A `while` expression produces `()`.

### `for`

`for` visits each value from an iterator:

```rust
let counts = [10, 20, 30];
for count in counts {
    println!("{count}");
}

for n in 1..4 {
    println!("{n}");
}
```

`1..4` yields `1`, `2`, and `3`. `1..=3` includes `3`. `(1..4).rev()` yields `3`, `2`, and `1`. Ranges were taught in 01.04.

A `for` loop over an array of `Copy` values leaves the array usable afterward. A `for` loop over values that are not `Copy` can move those values. Ownership of moved values is taught in Chapter 02.

`for` can also visit `char` values from a string: `for c in "Az".chars()`. String iteration was deferred from 01.05 to this subchapter.

A `for` loop is the usual way to walk an array, a slice, or a range. An index `while` loop still works, and it must keep the index inside the length.

### `match` as an expression

`match` compares a value with a series of patterns and runs the first matching arm:

```rust
let label = match records {
    0 => "empty",
    1 => "one",
    _ => "many",
};
```

Each arm is `pattern => expression`. Arms are separated by commas. A block arm can hold several statements.

`match` is exhaustive. Every possible value of the matched type must be covered. An `i32` match with only `1` and `2` is `E0004`. `_` matches any remaining value and does not bind that value. A name such as `other` also matches remaining values and binds them.

`|` joins patterns in one arm: `2 | 3 | 5`. An inclusive range pattern such as `13..=19` matches values in that range. Richer patterns, including destructuring of tuples and arrays, are taught in 01.09.

All arms of a `match` used as a value must produce the same type.

This subchapter uses `match` as a control-flow expression. Chapter 01.09 returns to patterns in more depth. Enums other than the `Option` values already seen from `get` belong with Chapter 03.

### `if let`, `while let`, and `let-else`

`if let` runs a block when a pattern matches:

```rust
let found = counts.get(1);
if let Some(value) = found {
    println!("{value}");
} else {
    println!("missing");
}
```

`get` was taught in 01.04. `Some(value)` binds the contained value. `if let` is useful when one pattern matters and the other cases can share an `else` or be ignored. `match` remains the form that checks every case.

`while let` repeats while a pattern continues to match:

```rust
let mut remaining = Some(3);
while let Some(n) = remaining {
    remaining = if n == 1 { None } else { Some(n - 1) };
}
```

When the pattern fails, the loop ends.

`let-else` binds a pattern in the surrounding scope, or takes an `else` path when the pattern fails:

```rust
let Some(value) = found else {
    return;
};
```

The `else` block must diverge: it must leave with `return`, `break`, `continue`, or `panic!`. An `else` block that only prints is `E0308`, because `let-else` expected a diverging block. After a successful `let-else`, `value` remains available in the following statements.

## Syntax and semantics

A control-flow expression is checked for types, then evaluated according to its condition, pattern, or iterator.

```rust
let records = 42;
let status = if records == 0 { "empty" } else { "ready" };

let mut processed = 0;
for n in 1..=3 {
    processed += n;
}
```

The compiler rejects a non-`bool` `if` or `while` condition with `E0308`. It rejects `if` arms of different types with `E0308`. It rejects an `if` value without `else` with `E0317`. It rejects `break value` from `while` or `for` with `E0571`. It rejects `break` outside a loop with `E0268`. It rejects a non-exhaustive `match` with `E0004`. It rejects a `let-else` `else` block that does not diverge.

Useful commands while studying control flow:

```console
cargo fmt
cargo check
cargo run
```

Write `if 1`, use `if` as a value without `else`, `break` with a value from `while`, omit `_` from a `match` on an integer, or write a `let-else` whose `else` block only prints, then read the compiler result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) chooses a label with `if` and `else`, then prints the result.
- [`02-progressive.rs`](examples/02-progressive.rs) combines `if`, `loop`, `while`, `for`, `match`, and `if let` with the types from 01.03 through 01.06.
- [`03-engineering.rs`](examples/03-engineering.rs) walks a batch of record sizes, stops at a limit, and reports a missing size with `if let`.

Read the theory first, then compile and run each example. Use an integer as an `if` condition, assign from an `if` without `else`, `break` with a value from `while`, remove the `_` arm from a `match`, or write a `let-else` whose `else` block does not diverge, and read the result.

## Common mistakes

- **Using an integer as a condition.** `if number` is rejected. Write `number != 0` or another comparison.
- **Using `if` as a value without `else`.** A missing `else` produces `()`. Add `else` with the same type as the `if` arm.
- **Giving `if` or `match` arms different types.** Every arm that contributes a value must produce one type.
- **Expecting `while` or `for` to `break` with a value.** Only `loop` returns a value from `break`. Store the result in a mutable binding when the loop is `while` or `for`.
- **Writing `break` or `continue` outside a loop.** Those keywords need an enclosing loop.
- **Forgetting a `match` arm.** Integer matches need `_` or a complete set of values. `E0004` names the uncovered cases.
- **Putting `_` before other arms.** Patterns are tried in order. A catch-all arm belongs last.
- **Using `if let` when every case needs a distinct action.** `match` checks exhaustiveness. `if let` handles one pattern.
- **Writing a `let-else` `else` block that continues.** The `else` block must diverge.
- **Walking an array with an index `while` loop and a stale length.** Prefer `for` over the array or slice.

## Engineering applications

Control flow shows up in ordinary program data:

- A status label is chosen with `if` or `match`.
- A batch is processed with `for` over an array, a slice, or a range of indexes.
- A retry or search uses `loop` and `break` with the found value.
- Nested scans use a loop label to leave both loops.
- A missing record from `get` is handled with `if let` or `let-else`.
- A countdown or remaining-capacity check uses `while`.

`rs-runframe` will accept or reject a record, walk a batch, and stop when a limit is reached. Those steps need a `bool` condition, a loop over the available records, and an explicit path for a missing value.

## Summary

- `if` and `while` require a `bool`. `if` can produce a value when every arm has the same type and `else` is present.
- `loop` repeats until `break`. `break value` returns a value from `loop`. `continue` starts the next iteration.
- Loop labels let `break` and `continue` name an outer loop.
- `for` walks a range, an array, a slice, or another iterator such as `chars`.
- `match` chooses the first matching arm, must be exhaustive, and can produce a value.
- `if let`, `while let`, and `let-else` act on one pattern. A `let-else` `else` block must diverge.
