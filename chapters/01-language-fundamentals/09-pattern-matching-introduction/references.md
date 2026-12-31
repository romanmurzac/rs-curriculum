# 01.09 - References

These sources support the pattern-matching introduction. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Patterns and Matching"
https://doc.rust-lang.org/book/ch19-00-patterns.html
Used for a pattern as syntax that describes the shape of a value, including literals, destructured tuples and arrays, names, and wildcards.

The Rust Programming Language, "All the Places Patterns Can Be Used", sections "`match` Arms", "`let` Statements", "Conditional `if let` Expressions", "`while let` Conditional Loops", "`for` Loops", and "Function Parameters"
https://doc.rust-lang.org/book/ch19-01-all-the-places-for-patterns.html
Used for patterns in `match`, `let`, `if let`, `while let`, `for`, and function parameters, including `let (x, y, z) = (1, 2, 3)`, the `E0308` error when the tuple arity differs, `for (index, value)` with `enumerate`, and a function that destructures a tuple argument. Closure parameters are taught in Chapter 04. Channels and threads in the `while let` example are taught in Chapter 06.

The Rust Programming Language, "Refutability: Whether a Pattern Might Fail to Match"
https://doc.rust-lang.org/book/ch19-02-refutability.html
Used for irrefutable patterns in `let`, function parameters, and `for`, refutable patterns such as `Some(x)`, `E0005` for a refutable `let`, and `let...else` as the form that handles the unmatched case. The `irrefutable_let_patterns` warning on `let x = 5 else` is part of the same section.

The Rust Programming Language, "Pattern Syntax", sections "Matching Literals", "Matching Named Variables", "Matching Multiple Patterns", "Matching Ranges of Values with `..=`", "Destructuring to Break Apart Values", "Ignoring Values in a Pattern", and "Using `@` Bindings"
https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html
Used for literals, shadowing names in a `match` arm, `|`, inclusive ranges, `_`, `_name`, `..`, and `@`. Struct and enum destructuring, nested struct and enum patterns, and match guards are taught in Chapter 03.

The Rust Programming Language, "Data Types", section "The Tuple Type"
https://doc.rust-lang.org/book/ch03-02-data-types.html
Used for `let (x, y, z) = tup` as tuple destructuring. Field access with `tup.0` was taught in 01.04.

The Rust Programming Language, "The `match` Control Flow Construct", sections "Patterns That Bind to Values", "The `Option<T>` `match` Pattern", "Matches Are Exhaustive", and "Catch-All Patterns and the `_` Placeholder"
https://doc.rust-lang.org/book/ch06-02-match.html
Used for a `match` that binds the inner value, `Some` and `None`, exhaustive arms, a catch-all name, `_`, first-match order, and the warning when a catch-all arm is placed before later arms. Custom enums are taught in Chapter 03.

The Rust Reference, "Patterns", sections "Destructuring", "Refutability", "Literal patterns", "Identifier patterns", "Wildcard pattern", "Rest pattern", "Range patterns", "Tuple patterns", "Slice patterns", "Path patterns", and "Or-patterns"
https://doc.rust-lang.org/reference/patterns.html
Used for pattern places, irrefutable and refutable patterns, literals, names, `_`, `..`, exclusive and inclusive ranges, tuple and slice patterns, `Some` and `None` as path patterns, and `|`. Struct, tuple-struct, reference, and binding-mode rules are taught in Chapter 02 and Chapter 03.

The Rust Reference, "`match` expressions", section "Or-patterns"
https://doc.rust-lang.org/reference/expressions/match-expr.html
Used for the scrutinee, the first matching arm, bindings scoped to the arm, `|`, inclusive range patterns, and the rule that every `|` alternative binds the same names. Match guards are taught in Chapter 03.

The Rust Reference, "Statements", section "`let` statements"
https://doc.rust-lang.org/reference/statements.html
Used for `let-else` with a refutable pattern and a diverging `else` block. `let-else` as control flow was taught in 01.07.

The Standard Library, enum `std::option::Option`, including `copied`
https://doc.rust-lang.org/std/option/enum.Option.html
Used for `Some` and `None`, and for `copied` when `get` returns `Option<&T>` and `T` implements `Copy`. `Option` as an error-handling type is taught in Chapter 03.

The Standard Library, primitive `slice`, including `get`
https://doc.rust-lang.org/std/primitive.slice.html
Used for `get` returning `Option` of a reference to the element, or `None` when the index is missing.

The Standard Library, `std::string::String`, including `as_str`
https://doc.rust-lang.org/std/string/struct.String.html
Used for viewing a `String` as `&str` before matching a string literal pattern.

The Standard Library, trait `std::iter::Iterator`, including `enumerate`
https://doc.rust-lang.org/std/iter/trait.Iterator.html
Used for `enumerate`, which yields `(usize, Item)` pairs that a `for` tuple pattern can bind.

The Standard Library, trait `std::marker::Copy`
https://doc.rust-lang.org/std/marker/trait.Copy.html
Used for destructuring a tuple of `Copy` fields while the original tuple remains usable, and for `copied` on `Option<&u32>`. Ownership of moved fields is taught in Chapter 02.

Rust By Example, "match"
https://doc.rust-lang.org/rust-by-example/flow_control/match.html
Used for a single literal, `|`, an inclusive range, `_`, exhaustive arms, and `match` as an expression.

Rust By Example, "Destructuring"
https://doc.rust-lang.org/rust-by-example/flow_control/match/destructuring.html
Used as the index of the official destructuring examples. Enum, pointer, and struct pages are taught in Chapter 02 and Chapter 03.

Rust By Example, "tuples"
https://doc.rust-lang.org/rust-by-example/flow_control/match/destructuring/destructure_tuple.html
Used for matching tuple fields, ignoring a field with `_` or `..`, and a catch-all arm.

Rust By Example, "arrays/slices"
https://doc.rust-lang.org/rust-by-example/flow_control/match/destructuring/destructure_slice.html
Used for array patterns, `_`, `..`, `tail @ ..`, and `[first, middle @ .., last]`.

Rust By Example, "Binding"
https://doc.rust-lang.org/rust-by-example/flow_control/match/binding.html
Used for `n @ 1..=12` and `Some(n @ 42)`, which bind a name and test a nested pattern together. Match guards mentioned on that page are taught in Chapter 03.

The rustc book, "Warn-by-default lints", sections "`unreachable_patterns`", "`unused_variables`", and "`irrefutable_let_patterns`"
https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html
Used for the warning on a later arm that no value can reach, the warning on an unused binding, and the warning on an irrefutable pattern in `if let`, `while let`, or `let-else`.

rustc error codes, "E0004"
https://doc.rust-lang.org/error_codes/E0004.html
Used for a non-exhaustive `match`, including an `Option` match that omits `None`.

rustc error codes, "E0005"
https://doc.rust-lang.org/error_codes/E0005.html
Used for a refutable pattern in a `let` binding, including `let Some(y) = x`.

rustc error codes, "E0308"
https://doc.rust-lang.org/error_codes/E0308.html
Used for a type mismatch, including a tuple pattern with the wrong field count and a `String` matched against a string literal.

rustc error codes, "E0408"
https://doc.rust-lang.org/error_codes/E0408.html
Used for an or-pattern whose alternatives do not bind the same names, including `Some(y) | None`.

rustc error codes, "E0527"
https://doc.rust-lang.org/error_codes/E0527.html
Used for an array or slice pattern whose element count differs from the matched array, and for `..` as the way to accept extra elements.

## Books

Programming Rust, 2nd Edition, Chapter 10, "Enums and Patterns", sections "Patterns", "Literals, Variables, and Wildcards in Patterns", "Tuple and Struct Patterns", "Array and Slice Patterns", "Matching Multiple Possibilities", and "Binding with @ Patterns"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch10.html
Used for patterns as the way to test a value's shape and unpack tuples, arrays, and slices, including literals, `_`, `|`, and `@`. Enum variants, struct patterns, reference patterns, and match guards are taught in Chapter 02 and Chapter 03.

Rust in Action, Chapter 2, "Language foundations", section "Match: Type-aware pattern matching"
https://www.rustinaction.com/
Used for exhaustive `match`, an inclusive range, `|`, `_`, and `match` as an expression that does not fall through.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
