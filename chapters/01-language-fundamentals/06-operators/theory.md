# Operators

## Introduction

An operator combines values, compares them, updates a binding, or produces a boolean result. In Rust, an operator expression is an expression: it evaluates to a value, and some operator expressions also change a place. Arithmetic, comparison, logical, bitwise, and assignment operators are the ordinary way to compute with the types already introduced in Chapter 01.

This subchapter covers arithmetic, comparison, logical, bitwise, and assignment operators. Chapter 01.02 introduced bindings, mutability, and assignment. Chapter 01.03 introduced the scalar types, integer overflow, and the `as` cast. Chapter 01.04 introduced tuples, arrays, slices, and ranges. Chapter 01.05 introduced `str`, `String`, and `String` concatenation with `+`. Control flow that consumes a `bool` is taught in 01.07. Functions are taught in 01.08. Pattern matching is taught in 01.09. Borrowing with `&` and dereference with `*` are taught in Chapter 02. The `?` operator and operator overloading for user-defined types are taught in Chapter 03.

Chapter 01.03 used `5 / 2` and `255u8 + 1` as typed operations. This subchapter explains the operator families, the types they accept, and the rules that decide precedence, short-circuit evaluation, and assignment.

## Core theory

### Operators as expressions

A binary operator is written between its operands: `left + right`. A unary operator is written before its operand: `-value` or `!flag`. Parentheses group an expression: `(1 + 2) * 3`. The language needs operators so ordinary computation has a compact, typed syntax. A small program adds two integers and binds the sum. The compiler checks that each operator accepts the operand types and that the result type matches the surrounding code.

```rust
let sum = 5 + 10;
let ready = true && false;
```

`sum` is `15`. `ready` is `false`. The operator expression produces a value that a `let` binding can hold.

Operands of arithmetic, comparison, and bitwise operators must have types the operator accepts. Rust converts `i32` to `u32` only when the program asks for a conversion, so mixed numeric types need an explicit conversion before `+` or `<` succeeds, as taught in 01.03. A reader who writes `1i32 + 1u32` should expect a type error, `E0308` or `E0277`.

Many of these operators can also be implemented for other types through traits in `std::ops` and `std::cmp`. Built-in types already implement them. Writing those implementations is a Chapter 03 topic.

### Arithmetic operators

The arithmetic operators are `+`, `-`, `*`, `/`, and `%`. Unary `-` negates a signed integer or a float. The language needs these operators so counts, sizes, and measurements can be computed. A small program adds, subtracts, multiplies, divides, and takes a remainder.

```rust
let sum = 5 + 10;
let difference = 95.5 - 4.3;
let product = 4 * 30;
let quotient = 56.7 / 32.2;
let truncated = -5 / 3;
let remainder = -5 % 3;
```

`sum` is `15`. Integer division truncates toward zero, so `truncated` is `-1`. The remainder has the sign of the dividend, so `remainder` is `-2`. Float division keeps a fractional result. Float remainder is also defined: `5.5 % 2.0` is `1.5`. A reader who expects `5 / 2` to keep a fraction should observe `2` and should use floats when the fractional part matters: `5.0 / 2.0`.

Unary `-` applies to signed integers and floats. `-1u8` does not compile. The compiler reports `E0600`: unary `-` cannot be applied to `u8`. A reader who writes `-1u8` should expect `E0600`.

Integer `+`, `-`, and `*` can overflow. Chapter 01.03 taught the overflow policy: a proven constant overflow is rejected, a runtime overflow panics in a debug build and wraps in a release build, and wrapping, saturating, or checked methods choose an explicit policy.

Integer division or remainder by zero panics. When the compiler can prove that the divisor is zero, `unconditional_panic` rejects the program. A runtime divisor of zero panics with `attempt to divide by zero`. Float division by `0.0` produces infinity or `NaN`. Float remainder with a zero divisor produces `NaN`. A reader who divides an integer by a runtime zero should expect a panic. Check the divisor, or use a method that reports the failure, after Chapter 03 introduces `Result` handling in depth.

`String` concatenation uses `+` with a `String` on the left and a `&str` on the right, as taught in 01.05. `"a" + "b"` does not compile: `E0369` reports that `+` cannot concatenate two `&str` values. `String + String` also fails, because the right operand must be `&str`. A reader who concatenates two string slices with `+` should expect `E0369`. Convert the left side to `String`, then add a `&str`.

### Comparison operators

The comparison operators are `==`, `!=`, `<`, `>`, `<=`, and `>=`. Each comparison produces a `bool`. The language needs comparisons so a program can ask whether two values are equal or ordered, and so later control flow can consume that `bool`. A small program compares two integers and binds the `bool`.

```rust
let same = 3 == 3;
let ordered = 'A' < 'B';
let text_order = "Hello" < "World";
```

`same`, `ordered`, and `text_order` are `true`. Integers, floats, `char`, `bool`, `&str`, arrays, and tuples of comparable fields can be compared when both operands have the same type. `i32 < u16` is a type mismatch, `E0308`. A reader who compares mixed numeric types should expect `E0308`.

Comparisons borrow their operands. After `name == "daily-load"`, a `String` named `name` remains usable. Arithmetic on a `String` with `+` moves the left-hand `String`. Ownership of moved values is taught in Chapter 02. The operator fact is that comparison leaves the compared bindings in place.

Comparison operators cannot be chained. `a == b == c` is rejected. The compiler asks for two comparisons joined with `&&`: `a == b && b == c`. Parentheses such as `(a == b) == c` compare a `bool` with a third value, which is a different question. A reader who writes `a == b == c` should expect a compile-time rejection.

Float comparison follows IEEE rules. `NaN == NaN` is `false`, and `NaN < 1.0` is `false`. A comparison with a proven `NaN` produces the `invalid_nan_comparisons` warning. `is_nan` tests for `NaN`. Binary floating point is approximate, so `0.1 + 0.2 == 0.3` is `false`.

### Logical operators

The logical operators are `&&`, `||`, and `!`. They operate on `bool`. The language needs logical operators so a program can combine boolean results. A small program binds `true && false` and prints the result.

```rust
let both = true && false;
let either = true || false;
let flipped = !true;
```

`both` is `false`. `either` is `true`. `flipped` is `false`.

`1 && 0` does not compile. The compiler reports `E0308`: `&&` expected `bool` and found an integer. A condition is a `bool`. Integers become `bool` only by an explicit comparison or cast. A reader who writes `1 && true` should expect `E0308`.

`&&` and `||` short-circuit. Short-circuit evaluation means the right operand runs only when its result can still change the outcome. `&&` evaluates the right operand only when the left operand is `true`. `||` evaluates the right operand only when the left operand is `false`. That rule lets a program skip work whose result cannot change the outcome.

```rust
let mut n = 0;
let skipped = false && { n = 1; true };
```

`skipped` is `false`, and `n` stays `0`. Blocks as expressions were introduced in 01.01. A reader who expected the block to run should observe that `n` remains `0`.

`&&` and `||` cannot be overloaded. Their short-circuit behavior is part of the language.

### Bitwise operators and shifts

The bitwise operators are `&`, `|`, `^`, `<<`, `>>`, and unary `!`. On integers they operate on bits. On `bool`, `&`, `|`, `^`, and `!` are logical operations that always evaluate both operands. The language needs bitwise operators so masks, flags, and packed fields can be combined at the bit level. A small program applies a mask to a bit pattern and prints the result.

```rust
let and_bits = 0b1010 & 0b1100;
let or_bits = 0b1010 | 0b1100;
let xor_bits = 0b1010 ^ 0b1100;
let shifted = 13 << 3;
let inverted = !0u8;
```

`and_bits` is `0b1000`. `or_bits` is `0b1110`. `xor_bits` is `0b0110`. `shifted` is `104`. `inverted` is `255`. Unary `!` on an integer is bitwise complement: `!6` is `-7` for a signed integer.

Right shift is arithmetic on signed integers and logical on unsigned integers. `-10 >> 2` is `-3`. `0x80u32 >> 2` fills with zeros.

A shift amount that is negative, or at least as large as the bit width of the left-hand type, overflows. Chapter 01.03 taught that this overflow panics even when overflow checks are disabled. `1u8 << 8` is rejected when the compiler can prove the shift amount. A reader who writes `1u8 << 8` should expect a compile-time rejection when the amount is a proven constant, and a panic when the amount is a runtime value.

`&` as a bitwise operator is distinct from `&` as a borrow. Borrowing is taught in Chapter 02. In `flags & mask`, both operands are values. In `&value`, the operator takes a reference.

`&&` short-circuits. `&` on `bool` evaluates both sides. Prefer `&&` and `||` for boolean conditions. Use `&`, `|`, and `^` when the program needs every operand evaluated, or when the operands are integer bit masks. A reader who replaces `&&` with `&` around a side effect should observe that the right-hand block still runs.

### Assignment and compound assignment

Assignment stores a value in a mutable place. A place is a location that can hold a value, such as a mutable binding, a tuple field, or an array element. The language needs assignment so a mutable binding can receive a new value. A small program binds a mutable count and assigns `4`.

```rust
let mut count = 3;
count = 4;
```

The binding must be mutable. `E0384` rejects assignment to an immutable binding, including compound assignment such as `count += 1`. Mutability was taught in 01.02. A reader who assigns to an immutable binding should expect `E0384`.

An assignment expression produces the unit value `()`. `a = b = 1` does not compile when `a` and `b` are integers: `b = 1` produces `()`, and `a` cannot store `()`.

Compound assignment combines an operator with assignment: `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=`, and `>>=`.

```rust
let mut records = 40;
records += 2;
records *= 1;
```

`records` becomes `42`. The operator and `=` form one token. `records + = 2` does not parse. A reader who inserts a space between `+` and `=` should expect a parse error.

Rust has no `++` or `--` operator. Increment with `count += 1`. A postfix `count++` is rejected, and the compiler suggests `+= 1`. A reader who writes `count++` should expect that rejection.

Compound assignment also produces `()`. The left-hand side must be a place, such as a mutable binding, a tuple field, or an array element. A reader who writes `records += 2` on an immutable binding should expect `E0384`.

### Precedence

Precedence decides how an unparenthesized expression is grouped. Multiplication, division, and remainder bind more tightly than addition and subtraction. Shifts bind less tightly than addition. Comparisons bind less tightly than arithmetic and bitwise operators. `&&` binds more tightly than `||`. Assignment binds least tightly among these operators. The language needs precedence so ordinary expressions have one grouping. Parentheses remain available when a reader should see the grouping explicitly.

```rust
let grouped = 1 + 2 * 3;
let shifted = 1 << 2 + 1;
let both = 1 < 2 && 2 < 3;
```

`grouped` is `7`. `shifted` is `8`, because the expression is `1 << (2 + 1)`. `both` is `true`.

Comparisons require parentheses when they would otherwise chain. Parentheses remain the readable way to state grouping when a reader might hesitate. A reader who writes `1 << 2 + 1` and expects `3` should observe `8`.

## Syntax and semantics

An operator expression is checked for types, then evaluated left to right, except for the short-circuit operators and the special evaluation order of assignment.

```rust
let records = 40 + 2;
let full = records == 42;
let mut remaining = 100;
remaining -= records;
```

The compiler rejects mixed numeric types with `E0308` or `E0277`. It rejects `&&` or `||` on non-`bool` operands with `E0308`. It rejects chained comparisons. It rejects assignment to an immutable binding with `E0384`. It rejects unary `-` on an unsigned integer with `E0600`. It rejects `++`. Proven division by zero is denied by `unconditional_panic`. A runtime division by zero panics.

Useful commands while studying operators:

```console
cargo fmt
cargo check
cargo run
```

Add an `i32` to a `u32`, write `a == b == c`, use `1 && true`, assign with `+=` to an immutable binding, write `count++`, or divide by a runtime zero, then read the compiler or the runtime result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) adds two integers, compares the result, and prints the arithmetic and boolean values.
- [`02-progressive.rs`](examples/02-progressive.rs) combines arithmetic, remainder, comparison, logical and bitwise operators, and compound assignment with the types from 01.03, 01.04, and 01.05.
- [`03-engineering.rs`](examples/03-engineering.rs) updates a processed-record count, tests remaining capacity, and combines status flags with bitwise operators.

Read the theory first, then compile and run each example. Mix `i32` and `u32` in `+`, chain two `==` operators, write `count++`, replace `&&` with `&` around a side effect, or divide by a runtime zero, and read the result.

## Common mistakes

- **Adding or comparing mixed numeric types.** `1i32 + 1u32` and `10i32 < 100u16` are type errors. Convert one operand explicitly.
- **Using an integer as a boolean.** `1 && true` is rejected. Write a comparison, or use a `bool`.
- **Chaining comparisons.** `a == b == c` does not mean “all three are equal.” Write `a == b && b == c`.
- **Expecting integer division to keep a fraction.** `5 / 2` is `2`. Use floats when the fractional part matters: `5.0 / 2.0`.
- **Dividing an integer by zero.** Integer `/` and `%` panic when the divisor is zero. Check the divisor, or use a method that reports the failure, after Chapter 03 introduces `Result` handling in depth.
- **Relying on ordinary `+` for overflow.** Overflow policy belongs with 01.03. Use `wrapping_*`, `saturating_*`, or `checked_*` when the policy must be explicit.
- **Using `&` or `|` when short-circuit evaluation is required.** `&&` and `||` skip the right operand when the left operand already decides the result.
- **Assigning to an immutable binding.** `count += 1` requires `mut`.
- **Writing `++`.** Increment with `+= 1`.
- **Concatenating two string slices with `+`.** Convert the left side to `String`, then add a `&str`.
- **Shifting by the bit width of the type.** `1u8 << 8` overflows. The shift amount must be smaller than the width.

## Engineering applications

Operators show up in ordinary program data:

- Record counts, buffer sizes, and remaining capacity use `+`, `-`, and `+=`.
- Batch completion uses `==`, `<`, and `>=` to produce a `bool`.
- Status checks combine flags with `&&` and `||`.
- Protocol masks, permission bits, and packed headers use `&`, `|`, `^`, and shifts.
- A processed-record total is updated with compound assignment.
- Text labels are compared with `==`. Concatenation uses `String + &str` or `format!`.

`rs-runframe` compares or combines the startup values with operators in 01.06 and prints a result of that comparison or combination. The name handling from 01.05 remains. Those values need matching types, a boolean condition built from comparisons, and an explicit update of the mutable totals. That step produces tag `v1.6.0`.

## Summary

- Arithmetic operators compute with integers and floats. Integer `/` truncates toward zero. Integer division by zero panics.
- Comparison operators produce a `bool`. Operands share one type. Comparisons need `&&` when more than two values are compared.
- `&&`, `||`, and `!` operate on `bool`. `&&` and `||` short-circuit.
- Bitwise operators and shifts operate on integer bits. On `bool`, `&`, `|`, and `^` evaluate both operands.
- Assignment and compound assignment require a mutable place and produce `()`. Increment with `+= 1`.
- Operands of mixed numeric types need an explicit conversion. Precedence groups unparenthesized expressions; parentheses make the grouping explicit.
