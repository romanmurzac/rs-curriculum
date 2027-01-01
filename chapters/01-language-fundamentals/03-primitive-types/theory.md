# Primitive types

## Introduction

Every Rust value has a type known at compile time. A type is the compile-time classification of a value: it decides which values are legal, how much space the value occupies, and which operations the value supports. Primitive types are the built-in types that name a single scalar value: an integer, a floating-point number, a boolean, or a character.

This subchapter covers integers, floats, booleans, characters, integer overflow, wrapping, saturating and checked arithmetic, casting, and numeric conversions. Chapter 01.02 introduced bindings and type inference. Operators themselves are taught in 01.06. Compound types are taught in 01.04. Strings and UTF-8 text are taught in 01.05. `Option` and `Result` as error-handling types are taught in Chapter 03. Unsafe integer methods belong with Chapter 07.

Chapter 01.02 treated `3` as an inferred integer and `true` as a boolean. This subchapter explains the types behind those values, what happens when an integer no longer fits, and how one numeric type is converted into another.

## Core theory

### Scalar types

A scalar type holds one value. The language needs scalar types so a count, a flag, a measurement, or a character has a precise meaning before those values are grouped into tuples or arrays. A small program binds an integer, a float, a boolean, and a character, then prints each value. The compiler checks that every use of a scalar matches the type of that scalar.

Rust’s four primary scalar types are integers, floating-point numbers, booleans, and characters.

Rust is statically typed. A binding, a function argument, and an expression each have one type. Rust does not implicitly convert one primitive type into another. An `i32` is not a `u32`, and a `bool` is not an integer, unless the program asks for a conversion. A small program that assigns `3u32` to a `u8` binding fails compilation with `E0308`. A reader should expect that diagnostic until an explicit conversion is written.

Primitive values implement `Copy`. Assigning one integer to another binding copies the bits. `Copy` means the value can be duplicated by copying its bits, and the original binding remains usable. Ownership of copied values is taught in Chapter 02. The type fact that matters now is that a primitive value can be used after it is copied.

### Integers

An integer is a whole number. The language needs integer types of several widths so a program can choose a range and a storage size that match the data. A small program binds a record count as a `u32` or an `i32`. The compiler checks that literals fit the selected type and that operations use one integer type at a time.

Rust provides signed and unsigned integers of several widths:

| Width | Signed | Unsigned |
|---|---|---|
| 8-bit | `i8` | `u8` |
| 16-bit | `i16` | `u16` |
| 32-bit | `i32` | `u32` |
| 64-bit | `i64` | `u64` |
| 128-bit | `i128` | `u128` |
| pointer width | `isize` | `usize` |

A signed type can hold negative values. An unsigned type holds zero and positive values. Signed integers use two’s complement, which is the bit representation that makes a negative value a specific pattern of bits. An `i8` ranges from `-128` to `127`. A `u8` ranges from `0` to `255`. Each type also exposes those bounds as `MIN` and `MAX`, such as `u8::MAX`.

`isize` and `usize` have the same width as a pointer on the target platform. They are at least 16 bits wide. Collection indexes and lengths use `usize`. Pointer-sized arithmetic is the other usual reason to choose them. A general count that fits in 32 bits is often written as `i32` or `u32`. A small program that indexes an array later in 01.04 uses `usize`. The compiler rejects a signed integer used as an array index. A reader who writes an `i32` index should expect a type error.

Integer literals can use several bases:

```rust
let decimal = 98_222;
let hex = 0xff;
let octal = 0o77;
let binary = 0b1111_0000;
let byte = b'A';
```

Underscores are visual separators. `98_222` is the same value as `98222`. A suffix names the type: `57u8`, `10i32`, `0usize`. A byte literal `b'A'` has type `u8`. A small program can write `0xff` for 255. The compiler checks that the literal digits are valid in the chosen base.

When a literal has no suffix and the surrounding code does not require a specific integer type, the literal defaults to `i32`. A later assignment or annotation can still select another type.

A literal that does not fit in the selected type is rejected. The `overflowing_literals` lint denies that case by default. `256u8` does not compile. A reader who writes `256u8` should expect a compile-time error from that lint and should choose a wider type or a value that fits.

The form `-128i8` is unary negation applied to `128i8`. For a signed type, that literal form is allowed even though `128` is outside the positive range of `i8`. Negating a runtime `i8` value of `-128` is overflow. Overflow policy is taught later in this subchapter.

### Floating-point numbers

A floating-point number can hold a fractional value. The language needs float types so a measurement can keep a fractional part. Rust has two primitive float types: `f32` and `f64`. Both follow IEEE 754. Both are signed. The default float type is `f64`. A small program binds `2.0` and receives `f64` by default.

```rust
let precise = 2.0;
let compact: f32 = 3.0;
```

`precise` is `f64`. `compact` is annotated as `f32`. A suffix can also select the type: `3.0f32`, `5f64`. The compiler checks that a float literal fits the selected float type.

Floats are an approximation of real numbers. Many decimal fractions cannot be stored exactly in binary floating point. Equality of floats needs care. `NaN` is not equal to itself. Infinity and `NaN` are values of the float types, written as constants such as `f64::INFINITY` and `f64::NAN`. They are not literal tokens. A reader who compares floats with `==` as if they were exact decimals should expect some equal-looking decimals to compare as unequal. `NaN == NaN` produces `false`.

Integer division truncates toward zero. Float division keeps a fractional result. Ordinary arithmetic operators are taught in 01.06. The type distinction is already required: `5 / 2` and `5.0 / 2.0` are different operations on different types.

### Booleans

`bool` has two values: `true` and `false`. A boolean occupies one byte. The only valid bit patterns are `0` for `false` and `1` for `true`. The language needs a dedicated boolean type so a condition has two legal values and so an integer cannot stand in for a flag by accident.

```rust
let ready: bool = true;
let failed = false;
```

A condition in `if` or `while` requires a `bool`. Those expressions are taught in 01.07. Comparisons produce a `bool`. Logical operators combine booleans. Operators are taught in 01.06.

Rust does not treat a boolean as an integer. `if 1` does not compile. A conversion from `bool` to an integer is explicit: `true as i32` is `1`, and `false as i32` is `0`. A reader who writes `if 1` should expect a type mismatch. A reader who needs a numeric flag writes an explicit cast.

### Characters

`char` is one Unicode scalar value. A Unicode scalar value is any code point except a surrogate. A `char` occupies four bytes, the same size as `u32`. The language needs `char` so one scalar value has a type distinct from a byte and from a string. Character literals use single quotes:

```rust
let letter = 'z';
let snowman = '☃';
let grinning = '😀';
let escaped = '\u{1F600}';
```

A string literal uses double quotes and is a different type. Strings are taught in 01.05. The compiler rejects a character literal that names an illegal scalar value.

The legal range is `U+0000` to `U+D7FF` and `U+E000` to `U+10FFFF`. A `char` is one scalar value. A user-perceived character can be one scalar value or a letter plus a combining mark. That text model is part of 01.05.

`char::from_u32` converts a `u32` into `Option<char>`. It returns `None` when the number is not a Unicode scalar value. `u32::from(c)` and `c as u32` produce the code point of a `char`. A small program can convert `'A'` to `65`. A reader who calls `char::from_u32` with a surrogate value should expect `None`.

### Integer overflow

Each integer type has a fixed range. An operation that produces a value outside that range overflows. The language needs a documented overflow policy so a program can know whether an out-of-range result is rejected, wrapped, clamped, or reported.

When the compiler can prove that an operation overflows, it rejects the program. `let n = 255u8 + 1` does not compile. The `arithmetic_overflow` lint denies that case. Overflow in a `const` initializer is also a compile-time error, `E0080`. A reader who writes `255u8 + 1` should expect a compile-time error. The compiler evaluates that constant addition during compilation.

When the overflowing values are known only at runtime, the build profile decides the behavior. The default `dev` profile enables overflow checks. `cargo run` uses that profile, so a runtime overflow in `+`, `-`, or `*` panics. The default `release` profile disables those checks. Overflow then wraps with two’s complement: a `u8` result of `256` becomes `0`. Relying on that wrap from ordinary operators hides a bug. Use an explicit wrapping method when wrap is the intended behavior.

```rust
let mut count = 255u8;
count = count + 1;
```

In a debug build, that addition panics. In a release build, `count` becomes `0`. A reader should run both `cargo run` and `cargo run --release` to observe the profile difference, and should still write an explicit method when the policy must be specified.

Two overflow cases panic even when overflow checks are disabled:

- Division or remainder of a signed minimum by `-1`, such as `i32::MIN / -1`
- A shift whose right-hand side is negative or at least as large as the bit width of the left-hand type

A reader should expect a panic in every profile for those two cases.

### Wrapping, saturating, and checked arithmetic

The standard library gives each integer type methods that choose an overflow policy. The language needs these methods so overflow behavior stays explicit and independent of the build profile. A small program adds `1` to `255u8` with one of these methods and inspects the chosen result.

- `wrapping_add`, `wrapping_sub`, and `wrapping_mul` wrap in every profile.
- `saturating_add`, `saturating_sub`, and `saturating_mul` clamp to `MIN` or `MAX`.
- `checked_add`, `checked_sub`, and `checked_mul` return `Option`. Overflow produces `None`. Success produces `Some(value)`.
- `overflowing_add`, `overflowing_sub`, and `overflowing_mul` return a pair: the wrapped value and a `bool` that reports whether overflow occurred.

```rust
let wrapped = 255u8.wrapping_add(1);
let saturated = 255u8.saturating_add(1);
let checked = 255u8.checked_add(1);
let (value, overflowed) = 255u8.overflowing_add(1);
```

`wrapped` is `0`. `saturated` is `255`. `checked` is `None`. `value` is `0` and `overflowed` is `true`.

`Option` and the pair returned by `overflowing_add` are used here as results of integer methods. Full treatment of `Option`, `Result`, and tuples comes later. The integer fact is the policy: wrap, saturate, or report overflow, with a result that does not depend on the build profile.

Use checked arithmetic when overflow is an error the caller must handle. Use saturating arithmetic when a counter should stop at the type bound. Use wrapping arithmetic when modular wrap is the specified behavior. A reader who discards the `None` from `checked_add` should expect the overflow to go unhandled.

Unsafe methods such as `unchecked_add` assume overflow cannot occur. They belong with Chapter 07.

### Casting with `as`

A cast is an explicit conversion written with `as`. The language needs casts so a program can request a well-defined numeric conversion, including truncation when truncation is intended. Rust does not implicitly convert one primitive type into another:

```rust
let count: u32 = 3;
// let wide: u64 = count; // error[E0308]: mismatched types
let wide = count as u64;
```

`as` performs an explicit cast. Numeric casts are well defined in Rust:

- A cast between integers of the same width reinterprets the bits. `-1i8 as u8` is `255`.
- A cast from a wider integer to a narrower integer keeps the low bits. `1000u16 as u8` is `232`.
- A cast from a narrower integer to a wider integer zero-extends an unsigned value and sign-extends a signed value.
- A cast from a float to an integer truncates toward zero. `42.9f32 as i32` is `42`. `NaN` becomes `0`. A value outside the integer range saturates to `MIN` or `MAX`.
- A cast from an integer to a float produces the closest representable float.
- A cast from `f32` to `f64` is lossless. A cast from `f64` to `f32` rounds to the nearest `f32`.

`as` always produces a value. It does not report that bits were discarded. A narrowing cast is appropriate when truncation is intended. A conversion that must preserve the value uses `From` or `TryFrom`. A reader who writes `let wide: u64 = count;` with `count` typed as `u32` should expect `E0308`. A reader who uses `as` to narrow a value that must fit should expect silent truncation.

`bool` and `char` cast to integers. `u8` casts to `char`. A float does not cast directly to `char`. A reader who writes `1.0 as char` should expect a compile-time error.

### Numeric conversions

`From` and `Into` perform lossless conversions. The language needs these traits so a conversion that preserves every value is named in the type system. `u8` converts to `u16`, `u32`, `i32`, and other wider integer types. `i32` does not implement `From<u32>`, because some `u32` values do not fit in `i32`.

```rust
let small: u8 = 42;
let wide = u32::from(small);
let also_wide: u32 = small.into();
```

`TryFrom` and `TryInto` perform conversions that can fail. The result is a `Result`. Success is `Ok(value)`. Failure is `Err`. Integer conversion failures use `TryFromIntError`. The language needs a fallible conversion so a narrowing that must preserve the value reports failure.

```rust
let fitted = u8::try_from(42u32);
let rejected = u8::try_from(300u32);
```

`fitted` is `Ok(42)`. `rejected` is `Err`. Handling `Result` in depth is a Chapter 03 topic. The conversion rule is already in force: a fallible numeric conversion reports failure and leaves the original value untruncated. A reader who passes `300` to `u8::try_from` should expect `Err`.

`From` is the usual spelling on the destination type: `u32::from(small)`. `into` infers the destination when the surrounding type is known. Traits themselves are taught in Chapter 03. These two traits are the standard numeric conversion API.

## Syntax and semantics

A primitive type can appear in a binding annotation, a suffix, or a cast:

```rust
let count: u32 = 3;
let same = 3u32;
let wide = count as u64;
```

The compiler rejects a type mismatch with `E0308`. It rejects a literal that overflows its type through `overflowing_literals`. It rejects a constant arithmetic overflow through `arithmetic_overflow` or `E0080`. Runtime overflow of ordinary integer operators panics when overflow checks are enabled.

Useful commands while studying these types:

```console
cargo fmt
cargo check
cargo run
cargo run --release
```

`cargo run` uses overflow checks. `cargo run --release` shows wrapping from ordinary operators. Prefer an explicit `wrapping_*`, `saturating_*`, or `checked_*` method when the overflow policy must stay specified.

Change a suffix, assign a `u32` to a `u8` without a conversion, or add `1` to a runtime `255u8` binding, then read the compiler or the runtime result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) binds an integer, a float, a boolean, and a character, then prints each value.
- [`02-progressive.rs`](examples/02-progressive.rs) combines primitive types with bindings and printing, and shows wrapping, saturating, and checked arithmetic on a `u8`.
- [`03-engineering.rs`](examples/03-engineering.rs) converts record counts and byte sizes with `as`, `From`, and `TryFrom`.

Read the theory first, then compile and run each example. Replace a wrapping add with ordinary `+` on a runtime `u8`, replace a lossless `From` conversion with `as`, or pass `300` to `u8::try_from`, and read the result.

## Common mistakes

- **Assigning one primitive type to another without a conversion.** `let n: u8 = 3u32` is a type mismatch. Use `as`, `From`, or `TryFrom` according to whether truncation is allowed.
- **Expecting a literal to keep a type that cannot hold it.** `256u8` is rejected. Choose a wider type, or write a value that fits.
- **Relying on release-mode wrap from `+`.** A proven constant overflow does not compile. A runtime overflow panics in debug builds and wraps in release builds. Write `wrapping_add` when wrap is intended.
- **Writing `255u8 + 1` and expecting a runtime result.** The compiler evaluates that constant addition and rejects the overflow.
- **Using `as` when the value must fit.** A narrowing `as` truncates. `TryFrom` reports the failure.
- **Treating `char` as a byte or as a user-perceived character.** A `char` is a Unicode scalar value. A byte is a `u8`. Text handling belongs with strings in 01.05.
- **Using an integer as a boolean.** Conditions require `bool`.
- **Comparing floats with `==` as if they were exact decimals.** Binary floating point is approximate. `NaN == NaN` is `false`.
- **Indexing with a signed integer.** Lengths and indexes use `usize`. Convert with an explicit conversion.
- **Ignoring `checked_add` overflow.** `None` means the result did not fit. Discarding that result hides the overflow.

## Engineering applications

Primitive types show up in ordinary program data:

- Counts, lengths, and indexes need an integer width that can hold the largest legal value.
- `usize` is the type of lengths and indexes. File sizes and network values often arrive as `u32` or `u64` and need a conversion.
- Status flags are `bool` values. Protocol bytes are `u8` values.
- Measurements that need a fractional part use `f64` unless a format requires `f32`.
- Overflow policy is part of the design: reject with `checked_*` or `TryFrom`, clamp with `saturating_*`, or wrap with `wrapping_*`.
- A cast with `as` is reserved for cases where truncation or reinterpretation is intended.

`rs-runframe` adds a numeric version or count beside the application name in 01.03 and prints both values. The name binding from 01.02 remains. Those values need an explicit type and an explicit overflow or conversion policy. That step produces tag `v1.3.0`.

## Summary

- The scalar primitives are integers, `f32` and `f64`, `bool`, and `char`.
- Integer literals default to `i32`. Float literals default to `f64`. Suffixes and annotations select another type.
- A constant overflow is a compile-time error. A runtime overflow panics in debug builds and wraps in release builds. Explicit methods choose wrap, saturation, or a checked result.
- Primitive types do not convert implicitly. `as` casts. `From` converts losslessly. `TryFrom` reports a failed conversion.
- `char` is a Unicode scalar value. `bool` is not an integer. `usize` is the length and index type.
