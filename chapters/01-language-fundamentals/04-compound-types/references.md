# 01.04 - References

These sources support the compound-types lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Data Types", sections "Compound Types", "The Tuple Type", "The Array Type", "Array Element Access", and "Invalid Array Element Access"
https://doc.rust-lang.org/book/ch03-02-data-types.html
Used for tuples, unit, field access, arrays, `[T; N]`, repeat initialization, zero-based indexing, and the panic on an out-of-range array index.

The Rust Programming Language, "The Slice Type", section "Other Slices"
https://doc.rust-lang.org/book/ch04-03-slices.html
Used for `&[T]` as a view of part of an array, `&a[1..3]`, and a slice as a pointer plus length. String slices are taught in 01.05.

The Rust Reference, "Tuple types"
https://doc.rust-lang.org/reference/types/tuple.html
Used for structural tuple types, arity, one-element tuples, numeric field names starting at `0`, and the unit type.

The Rust Reference, "Array types"
https://doc.rust-lang.org/reference/types/array.html
Used for `[T; N]`, a constant `usize` length, always-initialized elements, and bounds-checked access.

The Rust Reference, "Slice types"
https://doc.rust-lang.org/reference/types/slice.html
Used for unsized `[T]`, `&[T]`, `&mut [T]`, `Box<[T]>`, and bounds-checked slice access.

The Rust Reference, "Tuple and tuple indexing expressions"
https://doc.rust-lang.org/reference/expressions/tuple-expr.html
Used for tuple construction, the required comma in a one-element tuple, unit, and tuple index syntax.

The Rust Reference, "Array and array index expressions", sections "Array expressions" and "Array and slice indexing expressions"
https://doc.rust-lang.org/reference/expressions/array-expr.html
Used for listed and repeated array construction, `usize` indexes, compile-time checks of constant indexes, and runtime panics.

The Rust Reference, "Range expressions"
https://doc.rust-lang.org/reference/expressions/range-expr.html
Used for `..`, `..=`, and the legacy range types produced by current range syntax.

The Standard Library, primitive `tuple`
https://doc.rust-lang.org/std/primitive.tuple.html
Used for finite heterogeneous sequences and tuple field access.

The Standard Library, primitive `unit`
https://doc.rust-lang.org/std/primitive.unit.html
Used for `()` as the type and value with no other meaningful result.

The Standard Library, primitive `array`
https://doc.rust-lang.org/std/primitive.array.html
Used for `[T; N]`, listed and repeated construction, `Copy` of arrays whose elements implement `Copy`, and coercion from arrays to slices.

The Standard Library, primitive `slice`, including `len`, `get`, `first`, and `split_at`
https://doc.rust-lang.org/std/primitive.slice.html
Used for a dynamically sized view, empty slices, mutable slices, and `get` returning `Option`.

The Standard Library, `std::ops::Range`
https://doc.rust-lang.org/std/ops/struct.Range.html
Used for half-open `start..end`, public `start` and `end` fields, and range indexing of arrays.

The Standard Library, `std::ops::RangeInclusive`
https://doc.rust-lang.org/std/ops/struct.RangeInclusive.html
Used for inclusive `start..=end`, private fields, and `start()` and `end()`.

The Standard Library, `std::ops::RangeFrom`
https://doc.rust-lang.org/std/ops/struct.RangeFrom.html
Used for `start..` as a range bounded only below.

The Standard Library, `std::ops::RangeTo`
https://doc.rust-lang.org/std/ops/struct.RangeTo.html
Used for `..end` as a range bounded only above, including slice indexes such as `arr[..3]`.

The Standard Library, `std::ops::RangeFull`
https://doc.rust-lang.org/std/ops/struct.RangeFull.html
Used for `..` as the unbounded range that views a whole sequence.

The Standard Library, `std::ops::RangeToInclusive`
https://doc.rust-lang.org/std/ops/struct.RangeToInclusive.html
Used for `..=end` as a range that includes the end index.

The Standard Library, module `std::range`, section "Replacement range types"
https://doc.rust-lang.org/std/range/index.html
Used for the `Copy` replacement range types and the rule that they are constructed explicitly on current stable Rust.

The Standard Library, `std::range::Range`, including "Edition notes"
https://doc.rust-lang.org/std/range/struct.Range.html
Used for `Range::from(3..5)`, public bounds, and the statement that `start..end` does not construct this type today.

The Standard Library, module `std::range::legacy`
https://doc.rust-lang.org/std/range/legacy/index.html
Used for the legacy range types as equivalents of the types in `std::ops`.

The Standard Library, trait `std::ops::RangeBounds`
https://doc.rust-lang.org/std/ops/trait.RangeBounds.html
Used for the built-in range types produced by `..`, `a..`, `..b`, `..=c`, `d..e`, and `f..=g`.

The Standard Library, enum `std::ops::Bound`
https://doc.rust-lang.org/std/ops/enum.Bound.html
Used for included, excluded, and unbounded endpoints when a half-open range type cannot store every bound.

The Standard Library, enum `std::option::Option`
https://doc.rust-lang.org/std/option/enum.Option.html
Used for the `Some` and `None` results of `get` and `first`.

The Standard Library, trait `std::marker::Copy`
https://doc.rust-lang.org/std/marker/trait.Copy.html
Used for bit-wise copy of arrays and replacement ranges whose elements or bounds implement `Copy`. Legacy `Range` omits `Copy`. Ownership of copied values is taught in Chapter 02.

Rust By Example, "Tuples"
https://doc.rust-lang.org/rust-by-example/primitives/tuples.html
Used for mixed-type tuples, tuple indexing, one-element tuples, and `Debug` printing of tuples.

Rust By Example, "Arrays and Slices"
https://doc.rust-lang.org/rust-by-example/primitives/array.html
Used for `[T; length]`, repeat initialization, `&[T]`, range slices, empty slices, `get`, and out-of-range indexing.

The rustc book, "Deny-by-default lints", section "`unconditional_panic`"
https://doc.rust-lang.org/rustc/lints/listing/deny-by-default.html
Used for compile-time rejection of a proven out-of-range array index.

rustc error codes, "E0308"
https://doc.rust-lang.org/error_codes/E0308.html
Used for a type mismatch, including an array length that does not match its type and `1..3` used where `std::range::Range` was required.

rustc error codes, "E0609"
https://doc.rust-lang.org/error_codes/E0609.html
Used for access to a field that the type does not have, including an out-of-range tuple index.

rustc error codes, "E0616"
https://doc.rust-lang.org/error_codes/E0616.html
Used for access to a private field, including `RangeInclusive.start`.

rustc error codes, "E0277"
https://doc.rust-lang.org/error_codes/E0277.html
Used for a missing trait implementation, including an `i32` array index and `{:?}` on a tuple longer than twelve fields.

rustc error codes, "E0382"
https://doc.rust-lang.org/error_codes/E0382.html
Used for use of a moved value, including a legacy `Range` after assignment.

## Books

Programming Rust, 2nd Edition, Chapter 3, "Fundamental Types", sections "Tuples", "Arrays, Vectors, and Slices", "Arrays", and "Slices"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch03.html
Used for tuple field access, fixed-length arrays, `usize` indexes, and shared and mutable slices.

Rust in Action, Chapter 2, "Language foundations", sections "Making lists of things with arrays, slices, and vectors", "Arrays", and "Slices"
https://www.rustinaction.com/
Used for array type notation, repeat expressions, bounds-checked indexing, and slices as views.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
