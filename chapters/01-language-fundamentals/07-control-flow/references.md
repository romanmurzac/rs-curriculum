# 01.07 - References

These sources support the control-flow lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Control Flow", sections "`if` Expressions", "Handling Multiple Conditions with `else if`", "Using `if` in a `let` Statement", "Repetition with Loops", "Repeating Code with `loop`", "Returning Values from Loops", "Disambiguating with Loop Labels", "Streamlining Conditional Loops with `while`", and "Looping Through a Collection with `for`"
https://doc.rust-lang.org/book/ch03-05-control-flow.html
Used for a `bool` `if` condition, `else if`, `if` as a `let` value, `loop`, `break`, `continue`, `break` with a value, loop labels, `while`, `for` over an array, and `(1..4).rev()`. Functions that `return` from a loop are taught in 01.08.

The Rust Programming Language, "The `match` Control Flow Construct", sections "The `Option<T>` `match` Pattern", "Matches Are Exhaustive", and "Catch-All Patterns and the `_` Placeholder"
https://doc.rust-lang.org/book/ch06-02-match.html
Used for `match` as a control-flow expression, exhaustive arms, `_`, a catch-all name, and `match` on `Option`. Richer patterns and custom enums are taught in 01.09 and Chapter 03.

The Rust Programming Language, "Concise Control Flow with `if let` and `let...else`", section "Staying on the “Happy Path” with `let...else`"
https://doc.rust-lang.org/book/ch06-03-if-let.html
Used for `if let` as a single-pattern `match`, an `else` branch, the loss of exhaustive checking, and `let...else` that keeps the matching path in the surrounding scope.

The Rust Reference, "`if` expressions", sections "`if let` patterns", "Chains of conditions", and "2024 Edition differences"
https://doc.rust-lang.org/reference/expressions/if-expr.html
Used for `bool` conditions, `if let`, Edition 2024 `let` chains mixed with `bool` tests, left-to-right evaluation, parentheses around `||` next to a `let` condition, and the `()` result when no arm runs.

The Rust Reference, "Loops and other breakable expressions", sections "Infinite loops", "Predicate loops", "`while let` patterns", "Iterator loops", "Loop labels", "`break` expressions", "Labeled block expressions", "`continue` expressions", and "`break` and loop values"
https://doc.rust-lang.org/reference/expressions/loop-expr.html
Used for `loop`, `while`, `for`, labels, `break`, `continue`, `break` with a value from `loop`, `while` and `for` producing `()`, and labeled blocks that can also `break` with a value.

The Rust Reference, "`match` expressions", section "Or-patterns"
https://doc.rust-lang.org/reference/expressions/match-expr.html
Used for the first matching arm, `|` joining patterns, inclusive range patterns such as `2..=9`, and the requirement that every arm produce a compatible type. Match guards are taught with richer patterns in 01.09.

The Rust Reference, "Statements", section "`let` statements"
https://doc.rust-lang.org/reference/statements.html
Used for `let-else`, a refutable pattern with an `else` block, and the rule that the `else` block must diverge.

The Rust Reference, "Patterns", sections "Literal patterns", "Wildcard pattern", "Range patterns", and "Or-patterns"
https://doc.rust-lang.org/reference/patterns.html
Used for matching a literal, `_`, an inclusive range, and `|` in `match`, `if let`, `while let`, and `let-else`. Destructuring patterns are taught in 01.09.

The Rust Edition Guide, "Rust 2024", section "`let` chains in `if` and `while`"
https://doc.rust-lang.org/edition-guide/rust-2024/let-chains.html
Used for chaining `let` matches with `&&` in `if` and `while` on Edition 2024.

The Standard Library, enum `std::option::Option`
https://doc.rust-lang.org/std/option/enum.Option.html
Used for the `Some` and `None` results of `get` and `chars().nth`, including `if let Some(value)`. Handling `Option` as an error type is taught in Chapter 03.

The Standard Library, primitive `array`
https://doc.rust-lang.org/std/primitive.array.html
Used for iterating `[T; N]` by value and the edition note that a `for` loop over an array consumes the array unless the loop walks a reference. Ownership of moved values is taught in Chapter 02.

The Standard Library, primitive `slice`, including `get`
https://doc.rust-lang.org/std/primitive.slice.html
Used for `get` returning `Option` when an index may be missing.

The Standard Library, primitive `str`, including `chars`
https://doc.rust-lang.org/std/primitive.str.html
Used for iterating `char` values with `for c in "Az".chars()`.

The Standard Library, `std::ops::Range`
https://doc.rust-lang.org/std/ops/struct.Range.html
Used for `for n in 1..4` over a half-open range. Reverse iteration is provided by `Iterator::rev`.

The Standard Library, trait `std::iter::IntoIterator`
https://doc.rust-lang.org/std/iter/trait.IntoIterator.html
Used for the conversion that makes a range, an array, or a slice usable in `for`. Implementing `IntoIterator` is taught later.

The Standard Library, trait `std::iter::Iterator`, including `next` and `rev`
https://doc.rust-lang.org/std/iter/trait.Iterator.html
Used for yielding one value at a time until `None`, and for reversing a double-ended iterator such as `1..4`.

The Standard Library, trait `std::marker::Copy`
https://doc.rust-lang.org/std/marker/trait.Copy.html
Used for a `for` loop over an array of `Copy` values that leaves the array usable afterward. Ownership of copied values is taught in Chapter 02.

Rust By Example, "Flow of Control"
https://doc.rust-lang.org/rust-by-example/flow_control.html
Used as the index of the official examples for branching, loops, `match`, `if let`, `while let`, and `let-else`.

Rust By Example, "if/else"
https://doc.rust-lang.org/rust-by-example/flow_control/if_else.html
Used for optional parentheses, required blocks, `else if`, and `if` as an expression whose arms share one type.

Rust By Example, "loop"
https://doc.rust-lang.org/rust-by-example/flow_control/loop.html
Used for infinite `loop`, `continue` to skip the rest of an iteration, and `break` to leave the loop.

Rust By Example, "Returning from loops"
https://doc.rust-lang.org/rust-by-example/flow_control/loop/return.html
Used for `break counter * 2` as the value produced by `loop`.

Rust By Example, "Nesting and labels"
https://doc.rust-lang.org/rust-by-example/flow_control/loop/nested.html
Used for `'outer` labels and `break 'outer` from a nested loop.

Rust By Example, "while"
https://doc.rust-lang.org/rust-by-example/flow_control/while.html
Used for repeating a block while a condition remains `true`.

Rust By Example, "for loops", section "for and range"
https://doc.rust-lang.org/rust-by-example/flow_control/for.html
Used for `for` over `a..b` and `a..=b`, an empty reverse range, and `(1..10).rev()`. Iterator adapters such as `iter` and `into_iter` are taught with ownership in Chapter 02.

Rust By Example, "match"
https://doc.rust-lang.org/rust-by-example/flow_control/match.html
Used for a single literal, `|`, an inclusive range, `_`, exhaustive arms, and `match` as an expression.

Rust By Example, "if let"
https://doc.rust-lang.org/rust-by-example/flow_control/if_let.html
Used for `if let Some(i)`, an `else` branch, and a shorter form than `match` when one pattern matters.

Rust By Example, "while let"
https://doc.rust-lang.org/rust-by-example/flow_control/while_let.html
Used for repeating while `Some(i)` continues to match.

Rust By Example, "let-else"
https://doc.rust-lang.org/rust-by-example/flow_control/let_else.html
Used for a refutable `let` that binds in the surrounding scope or diverges with `return`, `break`, or `panic!`.

rustc error codes, "E0004"
https://doc.rust-lang.org/error_codes/E0004.html
Used for a non-exhaustive `match`, including an integer `match` without `_`.

rustc error codes, "E0308"
https://doc.rust-lang.org/error_codes/E0308.html
Used for a type mismatch, including a non-`bool` `if` condition, `if` arms of different types, and a `let-else` `else` block that does not diverge.

rustc error codes, "E0317"
https://doc.rust-lang.org/error_codes/E0317.html
Used for an `if` expression that is missing `else` when a value other than `()` is required.

rustc error codes, "E0571"
https://doc.rust-lang.org/error_codes/E0571.html
Used for `break` with a value from `while`, `for`, or `while let`.

rustc error codes, "E0268"
https://doc.rust-lang.org/error_codes/E0268.html
Used for `break` or `continue` outside a loop.

## Books

Programming Rust, 2nd Edition, Chapter 6, "Expressions", sections "if and match", "if let", "Loops", and "Control Flow in Loops"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch06.html
Used for `if` and `match` as expressions, `if let`, `loop`, `while`, `for`, `break`, and `continue`. `let-else` is covered by the official sources above.

Rust in Action, Chapter 2, "Language foundations", sections "Flow control", "For: The central pillar of iteration", "Continue: Skipping the rest of the current iteration", "While: Looping until a condition changes its state", "Loop: The basis for Rust's looping constructs", "Break: Aborting a loop", "If, if else, and else: Condition testing", and "Match: Type-aware pattern matching"
https://www.rustinaction.com/
Used for `for` as the usual loop, `continue`, `while`, `loop`, `break` including nested labels, `if` as a value-producing expression, and exhaustive `match`.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
