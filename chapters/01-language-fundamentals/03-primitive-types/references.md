# 01.03 - References

These sources support the primitive-types lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Data Types", sections "Scalar Types", "Integer Types", "Integer Overflow", "Floating-Point Types", "The Boolean Type", and "The Character Type"
https://doc.rust-lang.org/book/ch03-02-data-types.html
Used for the four scalar types, integer widths, literal forms, the `i32` and `f64` defaults, debug overflow panics, release wrapping, `wrapping_*`, `checked_*`, `overflowing_*`, `saturating_*`, `bool`, and `char` as a Unicode scalar value.

The Rust Reference, "Numeric types", sections "Integer types", "Floating-point types", and "Machine-dependent integer types"
https://doc.rust-lang.org/reference/types/numeric.html
Used for signed and unsigned ranges, two’s complement signed integers, IEEE 754 `f32` and `f64`, and the pointer width of `isize` and `usize`.

The Rust Reference, "Boolean type"
https://doc.rust-lang.org/reference/types/boolean.html
Used for `true` and `false`, the one-byte layout, and the valid bit patterns `0` and `1`.

The Rust Reference, "Character type"
https://doc.rust-lang.org/reference/types/textual.html
Used for `char` as a Unicode scalar value, the four-byte layout, and the legal code-point range.

The Rust Reference, "Literal expressions", sections "Integer literal expressions", "Floating-point literal expressions", "Boolean literal expressions", "Character literal expressions", and "Byte literal expressions"
https://doc.rust-lang.org/reference/expressions/literal-expr.html
Used for bases, suffixes, underscore separators, the `i32` and `f64` defaults, `true` and `false`, character escapes, and `b'A'` as a `u8`.

The Rust Reference, "Operator expressions", sections "Overflow" and "Type cast expressions"
https://doc.rust-lang.org/reference/expressions/operator-expr.html
Used for debug overflow panics, signed minimum division by `-1`, shift overflow, numeric `as` casts, float-to-integer saturation, and `bool` and `char` casts to integers.

The Rustonomicon, "Casts"
https://doc.rust-lang.org/nomicon/casts.html
Used for explicit `as` casts, the lack of implicit primitive conversion, and well-defined integer cast behavior.

The Standard Library, primitive `u8`
https://doc.rust-lang.org/std/primitive.u8.html
Used for `MIN`, `MAX`, and the wrapping, saturating, checked, and overflowing integer methods shown on a `u8`.

The Standard Library, primitive `i32`
https://doc.rust-lang.org/std/primitive.i32.html
Used for signed bounds and the same overflow-policy methods on a signed integer.

The Standard Library, primitive `f64`
https://doc.rust-lang.org/std/primitive.f64.html
Used for `INFINITY`, `NAN`, and floating-point values that are not literals.

The Standard Library, primitive `bool`
https://doc.rust-lang.org/std/primitive.bool.html
Used for the two boolean values and the casts `true as i32` and `false as i32`.

The Standard Library, primitive `char`, including `from_u32`
https://doc.rust-lang.org/std/primitive.char.html
Used for Unicode scalar values, `char::from_u32`, and conversion of a `char` to its code point.

The Standard Library, trait `std::convert::From`
https://doc.rust-lang.org/std/convert/trait.From.html
Used for lossless numeric conversions and the rule that `From` does not truncate.

The Standard Library, trait `std::convert::Into`
https://doc.rust-lang.org/std/convert/trait.Into.html
Used for `into` as the reciprocal of `From` when the destination type is known.

The Standard Library, trait `std::convert::TryFrom`
https://doc.rust-lang.org/std/convert/trait.TryFrom.html
Used for fallible integer conversions that return `Result` instead of truncating.

The Standard Library, trait `std::convert::TryInto`
https://doc.rust-lang.org/std/convert/trait.TryInto.html
Used for `try_into` as the reciprocal of `TryFrom`.

The Standard Library, `std::num::TryFromIntError`
https://doc.rust-lang.org/std/num/struct.TryFromIntError.html
Used for the error returned when a checked integer conversion fails.

The Standard Library, enum `std::option::Option`
https://doc.rust-lang.org/std/option/enum.Option.html
Used for the `Some` and `None` results of `checked_add` and `char::from_u32`.

The Standard Library, trait `std::marker::Copy`
https://doc.rust-lang.org/std/marker/trait.Copy.html
Used for bit-wise copy of primitive values. Ownership of copied values is taught in Chapter 02.

Rust By Example, "Primitives"
https://doc.rust-lang.org/rust-by-example/primitives.html
Used for scalar type annotations, suffixes, the `i32` and `f64` defaults, and inference from later use.

Rust By Example, "Literals and operators"
https://doc.rust-lang.org/rust-by-example/primitives/literals.html
Used for integer bases, underscore separators, suffixes, and character, boolean, and float literals.

Rust By Example, "Casting"
https://doc.rust-lang.org/rust-by-example/types/cast.html
Used for explicit `as` casts, integer truncation, `u8` to `char`, and saturating float-to-integer casts.

The rustc book, "Deny-by-default lints", sections "`arithmetic_overflow`", "`overflowing_literals`", and "`unconditional_panic`"
https://doc.rust-lang.org/rustc/lints/listing/deny-by-default.html
Used for compile-time rejection of proven overflow, out-of-range literals, and operations that always panic.

rustc error codes, "E0308"
https://doc.rust-lang.org/error_codes/E0308.html
Used for a type mismatch, including assignment of one primitive type to another without a conversion.

rustc error codes, "E0080"
https://doc.rust-lang.org/error_codes/E0080.html
Used for a constant expression that fails to evaluate, including integer overflow.

The Cargo Book, "Profiles", section "`overflow-checks`"
https://doc.rust-lang.org/cargo/reference/profiles.html
Used for the `dev` default that panics on runtime overflow and the `release` default that wraps.

The Cargo Book, "`cargo run`", option "`--release`"
https://doc.rust-lang.org/cargo/commands/cargo-run.html
Used for running the progressive overflow experiment under the `release` profile.

## Books

Programming Rust, 2nd Edition, Chapter 3, "Fundamental Types", sections "Integer Types", "Checked, Wrapping, Saturating, and Overflowing Arithmetic", "Floating-Point Types", "The bool Type", and "Characters"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch03.html
Used for integer widths, overflow methods, floats, booleans, characters, and numeric casts.

Rust in Action, Chapter 2, "Language foundations", section "Numbers"
https://www.rustinaction.com/
Used for integer and floating-point values, bases, and numeric types in a small program.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
