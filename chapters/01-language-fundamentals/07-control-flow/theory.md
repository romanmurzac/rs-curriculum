# Control flow

## Introduction

Control flow is the part of a program that chooses which statements run and how many times they run. A Rust program uses control flow when a status depends on a count, when a batch must be processed one item at a time, or when a missing value must take a different path from a present value. In Rust, `if`, `match`, and the three loop forms are expressions: each one produces a value, and some of them also repeat a block. A condition is a `bool`. A `match` chooses an arm by pattern. A loop repeats until a condition fails, an iterator ends, or `break` leaves the loop.

This subchapter covers `if`, `else`, loops, `while`, `for`, loop labels, `break`, `continue`, returning values from `loop`, `if let`, `while let`, `let-else`, and `match` as expressions. Chapter 01.01 introduced statements, expressions, and blocks. Chapter 01.03 introduced `bool` and noted that `if` and `while` require a `bool`. Chapter 01.04 introduced ranges and array indexing. Chapter 01.05 introduced `chars` and `bytes`. Chapter 01.06 introduced comparisons and logical operators that produce a `bool`. Functions are taught in 01.08. Pattern matching, including richer patterns and destructuring, is taught in 01.09. Growable collections, including `Vec`, are taught in 01.10. Ownership of values moved by a `for` loop is taught in Chapter 02. `Option` and `Result` as error-handling types are taught in Chapter 03. This subchapter uses `Option` as the `Some` and `None` results already returned by `get` and `chars().nth`.

Chapter 01.06 produced a `bool` such as `records == 42`. This subchapter uses that `bool` to choose a branch, repeat work, and produce a value from `if`, `match`, or `loop`.

## Core theory

### Control flow and expression-oriented branching

A program that always runs the same statements in the same order can print one fixed message. A program that must choose among messages, repeat a step, or stop early needs a way to change the order of execution. Rust provides that choice as expressions. An expression produces a value. A control-flow expression produces a value after it has chosen a path or finished repeating.

Chapter 01.01 already taught that a block is an expression. Control flow builds on that rule. The body of an `if`, a loop, or a `match` arm is a block. When the program needs the result of that control flow, the result is the value of the chosen block.

A small program can store a `bool`, choose a label from it, and print the label:

```rust
let records = 42;
let ready = records == 42;
let status = if ready { "ready" } else { "wait" };
println!("{status}");
```

The comparison `records == 42` was taught in 01.06. The `if` expression then uses that `bool` as the condition. The compiler checks the condition type, the types of the arms, and the rules that belong to each control-flow form. When a rule is broken, the compiler reports a type error or a control-flow error, and the program is not built.

### Conditions

A condition is the `bool` value that an `if` or a `while` tests. Rust requires that value to be a `bool` so that a number, a pointer, or a string cannot stand for true or false by accident. A comparison such as `number < 5` or `remaining != 0` produces the `bool` that the condition needs.

The compiler rejects a condition whose type is an integer, a character, or any other non-`bool` type. A reader who writes `if number` when `number` is an integer should expect `E0308`: expected `bool`, found integer. The repair is a comparison, such as `number != 0`.

### `if` expressions

An `if` expression evaluates a condition. When the condition is `true`, the first block runs. When the condition is `false` and an `else` block is present, that `else` block runs. Rust needs `if` because a program must be able to take one path for one observed state and another path for every other observed state.

```rust
let number = 3;
if number < 5 {
    println!("below five");
} else {
    println!("five or above");
}
```

This program prints `below five`, because `3 < 5` is `true`. Parentheses around the condition are optional. The block braces are required. The compiler checks that the condition is a `bool` and that each arm is a block. A missing brace, a missing condition, or a non-`bool` condition is rejected before the program runs.

### `else` and `else if`

`else` is the path taken when the `if` condition is `false`. The language needs `else` so that a false condition has an explicit destination. `else if` adds another condition after a previous condition has already been tested. The first `true` condition wins. Later conditions stay unevaluated after a match.

```rust
if number % 4 == 0 {
    println!("divisible by 4");
} else if number % 2 == 0 {
    println!("divisible by 2");
} else {
    println!("odd");
}
```

When `number` is `8`, the first condition is `true`, so the program prints `divisible by 4`. The later tests stay unevaluated. When `number` is `6`, the first condition is `false`, the second condition is `true`, and the program prints `divisible by 2`. When both tests are `false`, the `else` block runs.

The compiler checks each `else if` condition the same way it checks the first `if` condition: the condition must be a `bool`. An `else if` with an integer condition is `E0308`, the same type error as `if number`.

### `if` as an expression

Because `if` is an expression, it can produce a value that a `let` binding can hold. The language needs this form so that a choice can produce a value in one step.

```rust
let label = if number < 5 { "small" } else { "large" };
```

Both arms must produce the same type. The compiler needs that rule because `label` has one type, and that type must be known after the `if` finishes. `if condition { 5 } else { "six" }` is `E0308`: one arm is an integer and the other is a string slice.

An `if` used as a value needs an `else`. Without `else`, a false condition produces `()`. The compiler then sees two possible results of different meaning: the type of the `if` arm, and `()`. When a non-unit value is required, that mismatch is `E0317`. An `if` without `else` that is used for its effect has type `()`.

A reader who writes `let label = if number < 5 { "small" };` should expect `E0317`, because the missing `else` cannot produce `"small"` when the condition is `false`.

### `loop`

`loop` repeats its body until `break` leaves the loop. The language needs an unbounded loop because some tasks have no useful condition at the start: a search that stops when a value is found, or a wait that stops when a limit is reached.

```rust
let mut count = 0;
loop {
    count += 1;
    if count == 3 {
        break;
    }
}
```

This program runs the body three times and then leaves the loop. `break` is the keyword that ends the loop. `continue` skips the rest of the current iteration and starts the next one.

`break` and `continue` belong inside a loop. The compiler checks that each of those keywords has an enclosing loop. `break` outside a loop is `E0268`. The same error is reported for `continue` outside a loop. A reader who writes `break` after a loop has already ended should expect `E0268`.

`return` leaves the current function. Functions are taught in 01.08. Inside a loop, `break` leaves the loop, and `return` leaves the function.

### Returning a value from `loop`

A `loop` can return a value. `break value` leaves the loop and produces that value. The language needs this form because a search often wants the found value as the result of the loop.

```rust
let mut counter = 0;
let result = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2;
    }
};
```

`result` is `20`. The `loop` expression produces the value written after `break`.

`while` and `for` produce `()`. `break 5` inside `while` is rejected with `E0571`. `loop` and a labeled block can `break` with a value. A reader who writes `break 5` inside `while` should expect `E0571`.

### Loop labels

A nested loop can name an outer loop with a label. The label starts with a quote: `'outer`. The language needs labels because an unlabeled `break` or `continue` applies to the innermost loop. A search that must leave both an inner scan and an outer scan needs a way to name the outer loop.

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

`break 'outer` leaves the labeled outer loop. `continue 'outer` starts the next iteration of that outer loop. The compiler checks that a named label exists on an enclosing loop. A `break` that names a missing label is rejected.

### `while`

`while` repeats a block while a condition remains `true`. The language needs `while` when repetition should continue only while a tested state remains true: a countdown, a remaining-capacity check, or a scan that stops when a flag changes.

```rust
let mut remaining = 3;
while remaining != 0 {
    remaining -= 1;
}
```

The condition is checked before each iteration. When it becomes `false`, execution continues after the loop. The condition must be a `bool`. A `while` expression produces `()`.

The compiler applies the same condition rule as `if`. `while remaining` when `remaining` is an integer is `E0308`. A reader who expects `while` to produce a `break` value should expect `E0571` on `break 5`.

### `for`

`for` visits each value from an iterator. The language needs `for` because walking a sequence by hand with an index is easy to get wrong: the index can leave the length, and the loop must update the index on every step. `for` asks the sequence for the next value and stops when the sequence ends.

```rust
let counts = [10, 20, 30];
for count in counts {
    println!("{count}");
}

for n in 1..4 {
    println!("{n}");
}
```

`1..4` yields `1`, `2`, and `3`. `1..=3` includes `3`. `(1..4).rev()` yields `3`, `2`, and `1`. Ranges were taught in 01.04. The `for` loop uses those ranges as iterators.

A `for` loop over an array of `Copy` values leaves the array usable afterward. A `for` loop over values that are not `Copy` can move those values. Ownership of moved values is taught in Chapter 02.

`for` can also visit `char` values from a string: `for c in "Az".chars()`. String iteration was deferred from 01.05 to this subchapter.

A `for` loop is the usual way to walk an array, a slice, or a range. An index `while` loop still works, and it must keep the index inside the length. A stale length, or an index that grows past `len`, is a runtime panic when the program later indexes the sequence.

The compiler checks that the value after `in` can produce an iterator, and that the loop pattern accepts each yielded item. `for` produces `()`. `break` with a value from `for` is `E0571`.

### `match` as an expression

`match` compares a value with a series of patterns and runs the first matching arm. The language needs `match` when one value can take several distinct shapes, and each shape needs its own action. This subchapter uses `match` as a control-flow expression. Chapter 01.09 returns to patterns in more depth. Enums other than the `Option` values already seen from `get` belong with Chapter 03.

```rust
let label = match records {
    0 => "empty",
    1 => "one",
    _ => "many",
};
```

Each arm is `pattern => expression`. Arms are separated by commas. A block arm can hold several statements.

`match` is exhaustive. Every possible value of the matched type must be covered. The language needs that rule so that a later value cannot fall through a `match` with no arm to run. An `i32` match with `1` and `2` and with no remaining arm is `E0004`. `_` matches any remaining value and binds nothing. A name such as `other` also matches remaining values and binds them.

`|` joins patterns in one arm: `2 | 3 | 5`. An inclusive range pattern such as `13..=19` matches values in that range. Richer patterns, including destructuring of tuples and arrays, are taught in 01.09.

All arms of a `match` used as a value must produce the same type. A reader who omits `_` from a `match` on an integer should expect `E0004`, with the uncovered cases named by the compiler. A reader who places `_` before other arms should expect an `unreachable_patterns` warning, because later arms cannot run.

### `if let`

`if let` runs a block when a pattern matches. The language needs this form when one pattern matters and the other cases can share an `else` or be ignored. `match` remains the form that checks every case.

```rust
let found = counts.get(1);
if let Some(value) = found {
    println!("{value}");
} else {
    println!("missing");
}
```

`get` was taught in 01.04. `Some(value)` binds the contained value. When `found` is `None`, the `else` block runs, or nothing runs when `else` is omitted.

The compiler checks that the pattern can apply to the type of the tested value. `if let` does not require exhaustive coverage. A reader who uses `if let` when every case needs a distinct action still gets a compiling program, and the unmatched cases share one path or no path. Exhaustive checking belongs to `match`.

### Edition 2024 `let` chains

Edition 2024 allows a chain of conditions separated by `&&`, including `let` matches mixed with boolean tests. The language needs that chain so that a later test can use a name bound by an earlier `let` match.

```rust
if let Some(value) = found && *value > 10 {
    println!("{value}");
}
```

Each operand is evaluated from left to right until one fails. `||` next to a `let` condition needs parentheses. The `*` in `*value` reads the number behind a reference from `get`. Dereference with `*` is taught in Chapter 02. The control-flow fact that matters now is that the chain can mix a pattern match with a `bool` test.

The compiler checks that each boolean operand is a `bool`, and that a `let` operand is a pattern match. A chain that uses `||` beside a `let` condition without the required parentheses is rejected.

### `while let`

`while let` repeats while a pattern continues to match. The language needs this form when a loop should stop as soon as a value no longer has the expected shape, such as `Some` becoming `None`.

```rust
let mut remaining = Some(3);
while let Some(n) = remaining {
    remaining = if n == 1 { None } else { Some(n - 1) };
}
```

When the pattern fails, the loop ends. `while let` produces `()`. `break` with a value from `while let` is `E0571`, the same rule as `while` and `for`.

### `let-else`

`let-else` binds a pattern in the surrounding scope, or takes an `else` path when the pattern fails. The language needs this form so that a successful match can keep the bound names after the `let`, while a failed match leaves the current path.

```rust
let Some(value) = found else {
    return;
};
```

The `else` block must diverge: it must leave with `return`, `break`, `continue`, or `panic!`. Divergence is required because the bound names exist only after a successful match. An `else` block that continues would leave those names unbound.

An `else` block that only prints is `E0308`, because `let-else` expected a diverging block. After a successful `let-else`, `value` remains available in the following statements. A reader who writes a `let-else` whose `else` block only prints should expect `E0308`.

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

The compiler rejects a non-`bool` `if` or `while` condition with `E0308`. It rejects `if` arms of different types with `E0308`. It rejects an `if` value without `else` with `E0317`. It rejects `break value` from `while` or `for` with `E0571`. It rejects `break` outside a loop with `E0268`. It rejects a non-exhaustive `match` with `E0004`. It rejects a `let-else` `else` block that does not diverge with `E0308`.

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
- **Expecting `while` or `for` to `break` with a value.** `loop` returns a value from `break`. Store the result in a mutable binding when the loop is `while` or `for`.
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

Chapter 01.07 of `rs-runframe` chooses the printed status with control flow. That step produces tag `v1.7.0`. The program uses a `bool` condition or a short loop to decide what the binary prints.

## Summary

- `if` and `while` require a `bool`. `if` can produce a value when every arm has the same type and `else` is present.
- `loop` repeats until `break`. `break value` returns a value from `loop`. `continue` starts the next iteration.
- Loop labels let `break` and `continue` name an outer loop.
- `for` walks a range, an array, a slice, or another iterator such as `chars`.
- `match` chooses the first matching arm, must be exhaustive, and can produce a value.
- `if let`, `while let`, and `let-else` act on one pattern. A `let-else` `else` block must diverge.
