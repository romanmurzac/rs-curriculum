# Compound types

## Introduction

A compound type groups several values into one type. Rust’s built-in compound types are tuples and arrays. A slice is a view into a contiguous sequence of the same element type. A range names a span of values, and a range type is the value that range syntax constructs. Together these types let a program keep related data in one place, look at part of a sequence, and state which positions a view covers.

This subchapter covers tuples, arrays, slices, ranges, and range types. Chapter 01.03 introduced the scalar primitives that these types usually contain. Chapter 01.02 introduced the bindings that hold those values. Pattern matching, including tuple and array destructuring, is taught in 01.09. Strings and string slices are taught in 01.05. `Vec` and other growable collections are taught in 01.10. `for` loops over ranges and slices are taught in 01.07. Functions that take or return these types are taught in 01.08. Ownership and borrowing of slices are taught in Chapter 02. This subchapter uses `&` and `&mut` only as the syntax required to name a slice.

Chapter 01.03 treated `42` and `'R'` as single values. This subchapter explains how those values are grouped, indexed, sliced, and selected by a range.

## Core theory

### Tuples

A tuple is a fixed-length group of values. Each position can have its own type. The language needs tuples so a small group of related values with different types can travel as one value. A small program binds an identifier, a ratio, and a status flag as one tuple and then reads each field. The compiler checks the arity, the field types, and every field index.

A tuple of three fields is a different type from a tuple of two fields. The types `(i32, f64)` and `(f64, i32)` are also different, because field order is part of the type.

```rust
let record: (u32, f64, bool) = (42, 2.5, true);
```

Tuple fields are numbered from `0`. Field access uses a dot and that number:

```rust
let id = record.0;
let ratio = record.1;
let ready = record.2;
```

A tuple index is a decimal literal with no leading zeros, underscores, or suffix. `record.0` is a valid tuple index. `record.01` and `record.0i32` are invalid tuple indexes. An index that names a field outside the tuple is a compile-time error, `E0609`. A reader who writes `record.3` on a three-field tuple should expect `E0609`. A reader who writes `record[0]` should expect a compile-time error, because tuple fields use dotted numbers and arrays use square brackets.

A one-element tuple needs a trailing comma. `(5u32,)` has type `(u32,)`. `(5u32)` is the integer `5` inside parentheses. A reader who drops the trailing comma should expect the type to be the inner scalar.

The tuple with no fields is the unit type, written `()`. Its one value is also called unit. Expressions that have no other result produce unit, as introduced in 01.01.

Tuple types are structural. Two tuple types are the same type when their field types match position by position. Tuple structs, taught later, are a nominal form of the same idea: each named type is distinct even when its fields match.

Tuples implement `Debug` up to twelve fields. A tuple with thirteen or more fields lacks that `Debug` implementation, so `{:?}` does not print it. A reader who formats a thirteen-field tuple with `{:?}` should expect a compile-time error.

Pattern syntax such as `let (id, ratio, ready) = record;` also binds tuple fields. That destructuring form is a pattern. Patterns are taught in 01.09. Field access is already available in this subchapter.

### Arrays

An array is a fixed-length sequence of one element type. The array type is written `[T; N]`. `T` is the element type. `N` is a constant expression of type `usize` that gives the length. That length is part of the type. `[i32; 3]` and `[i32; 4]` are different types. The language needs arrays so a sequence of one type can have a compile-time length. A small program binds five counts and reads the first element. The compiler checks that every element has type `T` and that the number of listed elements matches `N`.

```rust
let counts: [u32; 5] = [1, 2, 3, 4, 5];
let zeros = [0u8; 8];
```

The first form lists every element. The second form, `[value; N]`, repeats one value `N` times. When `N` is greater than `1`, the repeated value must have a type that implements `Copy`, or the repeated expression must be a constant. Primitive values from 01.03 implement `Copy`, so `[0u8; 8]` is valid. A reader who lists a different number of elements than `N` should expect `E0308`. A reader who mixes element types, such as `[1, 2, "x"]`, should expect a type mismatch.

Every array element is initialized. An array with length `0` is allowed: `[u32; 0]` is an empty array.

An array is one contiguous block of `N` elements. The length is known at compile time. `counts.len()` returns that length as `usize`.

Array elements are accessed by a zero-based index of type `usize`:

```rust
let first = counts[0];
let second = counts[1];
```

A mutable array binding allows assignment through an index:

```rust
let mut counts = [1, 2, 3];
counts[1] = 9;
```

Indexing is bounds-checked. A constant index that the compiler can prove is outside the array is rejected. `let a = [1, 2, 3]; a[3]` fails to compile. The `unconditional_panic` lint denies that case. An index known only at runtime is checked when the program runs. An index equal to or greater than the length panics. A reader who treats a proven out-of-range constant index as a later runtime panic should expect a compile-time failure from `unconditional_panic`. A reader who indexes with a runtime value equal to the length should expect a panic.

`get` performs the same lookup and returns `Option`. A valid index produces `Some` of a reference to the element. An invalid index produces `None`. `get` also accepts a range and then returns `Some` of the matching subslice, or `None` when the range is outside the sequence. A small program uses `get` when a missing index is a normal case. Out-of-range `[]` panics. A reader who uses `[]` for a possibly missing index should expect a panic when the index is outside the array.

An array of size `N` coerces to a slice of the same element type. Most methods used with arrays, including `len`, `get`, `first`, and `split_at`, come from the slice type.

`Vec<T>` is the standard growable sequence. It is taught in 01.10. An array is the fixed-length form.

### Slices

A slice is a dynamically sized view of a contiguous sequence of type `[T]`. The length of a slice is known at runtime and is stored with the view. `[T]` itself has no compile-time size, so a program uses a slice through a pointer type. The language needs slices so a program can inspect part of a sequence without copying the elements into a second storage type. A small program borrows a middle window of an array and reads those elements.

- `&[T]` is a shared slice. It borrows the elements it views.
- `&mut [T]` is a mutable slice. It can change the elements it views.
- `Box<[T]>` owns a heap-allocated slice. Heap ownership is taught with Chapter 02 and later collection chapters.

A shared slice is usually just called a slice. Its type is written `&[T]`. A slice of an array is created by borrowing a range of that array:

```rust
let counts = [1, 2, 3, 4, 5];
let middle = &counts[1..3];
```

`middle` has type `&[i32]` and contains the elements `2` and `3`. The half-open range `1..3` starts at index `1` and stops before index `3`. `&counts[..]` views the whole array.

A slice stores a pointer to the first viewed element and a length. The source sequence keeps ownership of those elements. Changing or dropping the source sequence while the slice is still in use is rejected by the borrow checker. Those rules are taught in Chapter 02. The type fact that matters now is that a slice is a view, with a start and a length, into sequence data that already exists. A reader who keeps a slice and then changes the source array should expect a borrow-checker rejection.

Slice indexing uses the same `usize` indexes and range forms as array indexing. An out-of-range index or range panics at runtime. `slice.get(index)` returns `None` when the index is missing, and `Some` of a reference when the index is valid.

Empty slices are valid. `&counts[0..0]`, `&counts[3..3]`, and `&[]` are empty slices of the corresponding element type. A range is valid when its start is less than or equal to its end, and both ends lie within `0..=len`. A start greater than the length, or an end past the length, is out of range. A range whose start is greater than its end panics. A reader who writes `&a[2..1]` should expect a panic. A reader who writes `&a[0..=a.len()]` should expect an out-of-range panic, because the last valid inclusive end is `a.len() - 1`. The half-open form `&a[0..a.len()]` views the whole sequence.

A mutable slice can change the viewed elements:

```rust
let mut counts = [1, 2, 3, 4];
let middle = &mut counts[1..3];
middle[0] = 9;
```

After that assignment, `counts` is `[1, 9, 3, 4]`. The mutable borrow of `middle` must end before `counts` is used again. Chapter 02 explains that rule in full.

Arrays coerce to slices. A function or binding that expects `&[T]` can receive `&array` or a sliced range of that array.

String slices have type `&str`. They are views into UTF-8 text and follow extra boundary rules. String slices are taught in 01.05. This subchapter uses array slices of numeric or other non-text element types. A reader who treats `&str` as an ordinary `&[T]` should expect the UTF-8 boundary rules of 01.05.

### Ranges and range types

Range syntax constructs a range value. A range is a span with a start, an end, or both. The language needs ranges so a program can name a window of positions and so slicing and later iteration share one syntax. A small program writes `1..3` and uses that value, or uses the same syntax to slice an array. The compiler checks that a range value has the type the surrounding code requires.

Each form produces a specific range type:

| Syntax | Type | Meaning |
|---|---|---|
| `start..end` | `std::ops::Range` | `start <= x < end` |
| `start..` | `std::ops::RangeFrom` | `start <= x` |
| `..end` | `std::ops::RangeTo` | `x < end` |
| `..` | `std::ops::RangeFull` | every position |
| `start..=end` | `std::ops::RangeInclusive` | `start <= x <= end` |
| `..=end` | `std::ops::RangeToInclusive` | `x <= end` |

```rust
let half_open = 1..3;
let inclusive = 1..=3;
```

`1..3` is a `Range`. It contains `1` and `2`, and it stops before `3`. `1..=3` is a `RangeInclusive`. It contains `1`, `2`, and `3`. A half-open range is empty when `start >= end`. An inclusive range is empty unless `start <= end`.

`Range` stores public fields `start` and `end`. `RangeInclusive` keeps its fields private. Its bounds are read with `start()` and `end()`. After an inclusive range has been used as an iterator, those methods can return unspecified values. Emptiness is then tested with `is_empty()`. A reader who writes `inclusive.start` should expect `E0616` and a diagnostic that points at `start()` or `end()`.

The documented public path of the half-open type is `std::ops::Range`. The same type is also available as `std::range::legacy::Range`. Range syntax on current stable Rust constructs these legacy types.

A second set of range types lives in `std::range`. `std::range::Range` has the same half-open meaning, public `start` and `end` fields, and can be `Copy` when its bound type is `Copy`. It is constructed explicitly, for example `std::range::Range::from(1..3)` or `(1..3).into()`. The syntax `1..3` produces `std::ops::Range`. Assigning `1..3` to a binding annotated as `std::range::Range<i32>` is a type mismatch, `E0308`. The replacement types are intended to become the types of range syntax in a future edition. Current stable syntax still produces the legacy types. A reader who annotates `let r: std::range::Range<i32> = 1..3;` should expect `E0308`.

Legacy `Range` implements `Iterator` and omits `Copy`. Assigning one `Range` binding to another moves the value. Using the first binding after that move is `E0382`. `std::range::Range<i32>` is `Copy`, so the original binding remains usable after assignment. Ownership and `Copy` are taught in Chapter 02. The range fact that matters now is that the type produced by `..` and the type in `std::range` are distinct types with different `Copy` behavior. A reader who uses a legacy `Range` after moving it should expect `E0382`.

Ranges index arrays and slices. `counts[1..3]` is a subslice of elements. `counts[1..=3]` includes the element at index `3`. `counts[1..]` starts at `1` and continues through the last element. `counts[..3]` starts at `0` and stops before `3`. `counts[..]` is the whole sequence.

Ranges also select values in iteration. `for n in 1..4` is taught with control flow in 01.07. The range value and its bounds are already defined here.

A `Range<u8>` has no exclusive end that can store the span covering every `u8` value, because that end would sit past `u8::MAX`. `(Bound<T>, Bound<T>)` can store an arbitrary bound pair. Ordinary array and slice ranges use `usize` bounds and the six syntax forms above.

## Syntax and semantics

A compound value can be written directly, annotated, indexed, and sliced:

```rust
let record: (u32, bool) = (42, true);
let counts: [u32; 3] = [10, 20, 30];
let view: &[u32] = &counts[1..3];
let first = counts[0];
let id = record.0;
```

The compiler rejects a type mismatch with `E0308`, including an array whose length does not match its type, an array element of the wrong type, and a range syntax value used where `std::range::Range` was required. It rejects an unknown tuple field with `E0609`. It rejects a private `RangeInclusive` field access with `E0616` and points at the `start()` or `end()` method. It rejects a non-`usize` array index because slice indexes are `usize` values or ranges of `usize`. It rejects a proven constant out-of-range array index through `unconditional_panic`. A runtime out-of-range index, a slice range past the length, and a slice range whose start is greater than its end panic.

Useful commands while studying these types:

```console
cargo fmt
cargo check
cargo run
```

Change a tuple field index, give an array a length that does not match its elements, index past the last element, or slice with `1..=len`, then read the compiler or the runtime result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) binds a tuple and an array, then prints a tuple field and an array element.
- [`02-progressive.rs`](examples/02-progressive.rs) combines tuples, arrays, slices, and ranges with the primitive types and bindings from 01.02 and 01.03.
- [`03-engineering.rs`](examples/03-engineering.rs) views a fixed batch of record sizes as a slice and selects a subrange with range syntax.

Read the theory first, then compile and run each example. Drop the trailing comma from a one-element tuple, index an array with an `i32`, replace `1..3` with `1..=3` in a slice, or call `get` with an index past the end, and read the result.

## Common mistakes

- **Writing a one-element tuple without a comma.** `(5u32)` is an integer in parentheses. `(5u32,)` is a tuple.
- **Accessing a tuple with square brackets.** Tuple fields use `.0`, `.1`, and later numbers. Arrays and slices use `[index]`.
- **Mixing element types in an array.** `[1, 2, "x"]` is a type mismatch. Every array element has the same type. A tuple can hold different types in different positions.
- **Giving an array a length that does not match its type.** `let a: [i32; 2] = [1, 2, 3];` is a type mismatch. The length is part of `[T; N]`.
- **Indexing with a signed integer.** Array and slice indexes use `usize`. Convert an `i32` or `u32` count before using it as an index.
- **Treating a constant out-of-range index as a runtime panic.** When the compiler can prove the index is outside the array, `unconditional_panic` rejects the program.
- **Using `[]` when a missing element is a normal case.** Out-of-range `[]` panics. `get` returns `None`.
- **Slicing with an inclusive end equal to the length.** `&a[0..=a.len()]` is out of range. The last valid inclusive end is `a.len() - 1`. The half-open form `&a[0..a.len()]` views the whole sequence.
- **Writing a slice range whose start is greater than its end.** `&a[2..1]` panics. The start must be less than or equal to the end.
- **Reading `RangeInclusive` bounds as public fields.** Inclusive range fields are private. Use `start()` and `end()`.
- **Expecting `1..3` to have type `std::range::Range`.** Current range syntax produces `std::ops::Range`. Convert explicitly when the replacement type is required.
- **Using a legacy `Range` after moving it.** `std::ops::Range` omits `Copy`. Copy the bounds, clone the range, or use the replacement `std::range::Range` when a `Copy` range is required.
- **Treating a string slice as an array slice.** `&str` is a UTF-8 text view and is taught in 01.05. `&[T]` is the general slice type.
- **Keeping a slice and then changing the source sequence.** A slice borrows the sequence it views. Borrowing rules are taught in Chapter 02.

## Engineering applications

Compound types show up in ordinary program data:

- A small group of related values with different types can be a tuple: an identifier, a size, and a status flag.
- A fixed table, a header of known length, or a batch whose size is a compile-time constant can be an array.
- A function or local that needs to inspect part of a sequence can take or bind a slice.
- A start index and a length, written as a range, select that slice.
- `len`, `get`, `first`, and `split_at` inspect a sequence without inventing a second storage type.
- A missing index is handled with `get` when absence is expected, and with a bounds check before `[]` when the index is required to be valid.

`rs-runframe` groups the startup values in a tuple or an array in 01.04 and prints values taken from that group. The name and number from 01.02 and 01.03 remain. Those values need an explicit grouping type, an explicit length, and a range that stays inside that length. That step produces tag `v1.4.0`.

## Summary

- A tuple is a fixed-length group of fields that can have different types. Fields are accessed by number, starting at `0`.
- An array has type `[T; N]`. Every element has type `T`, and the length `N` is part of the type.
- A slice is a view of type `[T]`, used as `&[T]` or `&mut [T]`. It stores a start and a length. The source sequence keeps ownership of the elements.
- Range syntax constructs range types. `start..end` is half-open. `start..=end` includes the end.
- Current range syntax produces the legacy types in `std::ops`. The replacement types in `std::range` are constructed explicitly.
- Array and slice indexes use `usize`. Constant out-of-range array indexes are rejected. Runtime out-of-range access panics. `get` returns `Option`.
