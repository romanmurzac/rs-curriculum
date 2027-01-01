# Collections introduction

## Introduction

A collection stores more than one value and can grow or shrink while the program runs. The values live on the heap, so the length does not have to be known at compile time. This subchapter introduces three collections used throughout Rust programs: `Vec<T>` for a growable sequence, `HashMap<K, V>` for a key-to-value map, and `HashSet<T>` for a set of unique values.

This subchapter covers `Vec`, `HashMap`, `HashSet`, and common operations. Chapter 01.04 introduced arrays and slices, whose length is fixed or is a view of existing elements. Chapter 01.05 introduced `String` as the owned growable string. Chapter 01.07 introduced `for`. Chapter 01.08 introduced functions that take `&[T]`. Chapter 01.09 introduced patterns used with `get` and with `for (key, value)`. Modules and `use` are taught in 01.11. Other collections, including `VecDeque`, `BTreeMap`, `BTreeSet`, and `BinaryHeap`, and the `HashMap` entry API in depth, are taught in Chapter 04. Iterators, `collect`, and closures are taught in Chapter 04. Ownership of moved `String` keys and values is taught in Chapter 02. Custom `Hash` and `Eq` keys are taught in Chapter 04. This subchapter writes `use std::collections::HashMap` and `use std::collections::HashSet` as the import those types need. `Vec` is already available without an import.

Chapter 01.04 kept a batch in `[u32; 4]`. This subchapter keeps a batch whose length can change, looks up a job by name, and remembers which names have already been seen.

## Core theory

### Collections and the heap

An array `[T; N]` has a length that is part of the type. A `Vec<T>` stores the same element type in a growable buffer. A slice `&[T]` views elements that already exist. A collection owns its elements and can change length after it is created. The language needs collections because many programs learn their length while they run: names arrive, records are accepted, and a batch grows.

The heap is the storage that can grow after the program starts. An array of a known length can live in a fixed place. A collection that may receive more elements keeps those elements in heap storage and updates its length as the program runs.

The standard library also provides maps and sets. `HashMap<K, V>` finds a value by key. `HashSet<T>` records whether a value is present. Both hash collections require keys or elements that implement `Eq` and `Hash`.

`Eq` is the equality trait a hash collection uses to decide whether two keys or two elements are the same value. `Hash` is the trait that turns a key or element into a hash used to find the stored entry. The language needs both traits so that lookup can find a key by hash and then confirm equality. Integers, `bool`, `char`, and string types already implement `Eq` and `Hash`. A small program can use those types as keys or set elements. Custom key types are taught in Chapter 04.

The compiler checks that a key type implements the traits a hash map requires. A reader who later tries a custom type that lacks those traits should expect a compile-time rejection. This introduction stays with keys that already meet the requirement.

`Vec` is in the prelude. `HashMap` and `HashSet` live in `std::collections` and need a `use` declaration. The prelude is the set of names already in scope. A type outside the prelude must be imported or written with its full path.

The compiler checks element types, key types, mutability, and imports. A missing import, an unknown element type, or a `push` on an immutable binding is rejected before the program runs. Runtime indexing of a missing position panics.

### Type parameters on collections

`Vec<T>` is a vector whose elements all have type `T`. `HashMap<K, V>` is a map with key type `K` and value type `V`. `HashSet<T>` is a set of values of type `T`. The language needs these type parameters so that one collection holds one kind of value, and so that the compiler can check every `push`, `insert`, and `get`.

A small program can declare the element type and then store values of that type:

```rust
let counts: Vec<u32> = vec![10, 20, 30];
```

Every element of `counts` is a `u32`. `vec![1, true]` is `E0308`, because one element is an integer and the other is a `bool`. A reader who mixes element types should expect `E0308`.

### Creating a vector

`Vec::new` creates an empty vector. An empty vector needs a known element type. The compiler needs that type because later `push` calls and later reads must agree on `T`.

`let v = Vec::new();` with no later use that fixes the type is `E0282`. Write `let v: Vec<i32> = Vec::new();`, or push a value so the compiler can infer the type.

```rust
let mut records = Vec::new();
records.push(42);
```

Here `push` supplies the element type. After that `push`, `records` is a `Vec` of the type of `42`.

`vec!` creates a vector from a list, or repeats one value:

```rust
let counts = vec![10, 20, 30];
let zeros = vec![0; 3];
```

`vec![0; 3]` produces `[0, 0, 0]`. Every element of a vector has the same type.

`Vec::with_capacity(4)` creates an empty vector with room for at least four elements. `len` is the number of stored elements. `capacity` is the allocated room. Length and capacity are different numbers. The language keeps both numbers because a vector can reserve room before the elements arrive, and `len` still reports how many elements are stored.

A reader who writes `Vec::new()` with no type and no later `push` should expect `E0282`.

### Updating a vector

`push` appends one element. The vector must be `mut`, because `push` changes the stored sequence. The language needs mutable access for growth so that an immutable vector cannot change length by accident.

```rust
let mut counts = vec![10, 20];
counts.push(30);
```

After this `push`, `counts` holds `[10, 20, 30]`. `v.push(4)` on an immutable vector is `E0596`. A reader who pushes onto an immutable vector should expect `E0596`, which names the immutable binding.

`pop` removes and returns the last element as `Option<T>`. An empty vector returns `None`.

```rust
let mut counts = vec![10, 20, 30];
let last = counts.pop();
```

`last` is `Some(30)`. After the call, `counts` holds `[10, 20]`.

`clear` removes every element and leaves the vector empty.

### Indexing a vector

Indexing uses a `usize` and yields the element. `&counts[1]` is a reference to that element. The language provides indexing when the program treats a missing position as a defect: the index is required to be valid.

A missing index panics at runtime. `vec![1, 2, 3][100]` panics with `index out of bounds: the len is 3 but the index is 100`. An `i32` index is `E0277`. The compiler checks the index type. A reader who indexes a vector with `i32` should expect `E0277`. A reader who indexes `vec![1, 2, 3]` at `100` should expect a runtime panic with that bounds message.

### `get` and other vector reads

`get` returns `Option<&T>`. A present index is `Some`. A missing index is `None`. The language needs `get` when absence is an expected result: the program can match `Some` or `None` and continue.

```rust
let counts = vec![10, 20, 30];
println!("{}", counts[1]);
println!("{:?}", counts.get(1));
println!("{:?}", counts.get(9));
```

This prints `20`, `Some(20)`, and `None`.

`first` and `last` return `Option<&T>` for the ends of the vector. `contains` reports whether a value is present. `len` and `is_empty` report the size.

A `Vec<T>` can be used where a slice is expected. `sum(&counts)` accepts a `&Vec<u32>` as `&[u32]`. After the call, the vector remains usable.

### Iterating over a vector

`for n in &counts` visits each element by reference and leaves the vector usable:

```rust
let counts = vec![10, 20, 30];
let mut sum = 0;
for n in &counts {
    sum += n;
}
```

`for` was taught in 01.07. Walking a vector by reference is the usual way to read every element and keep the vector.

`for n in &mut counts` visits mutable references. Updating the element uses `*n += 1`. The dereference rules for that `*` are taught in Chapter 02.

A `for` loop over the vector by value can move elements that are not `Copy`. Ownership of that move is taught in Chapter 02. This subchapter iterates with `&` or `&mut`.

Holding `&counts[0]` and then calling `counts.push` is `E0502` when the reference is used afterward. A push can reallocate the buffer. The borrowing rules that explain that error are taught in Chapter 02. A reader who keeps an element reference across a `push` and then uses that reference should expect `E0502`.

### Importing a hash map

A hash map stores one value per unique key. `HashMap` is outside the prelude, so a program imports the type before it can write `HashMap::new`. The language keeps `HashMap` in `std::collections` because maps are used often, and a `use` declaration names that type in the current scope.

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);
```

`HashMap::new()` without that import is `E0433`. The compiler suggests `use std::collections::HashMap;`. A reader who writes `HashMap::new()` with no import should expect `E0433`.

All keys have one type. All values have one type. A map can use `&str` keys, or `String` keys.

### Inserting into a hash map

`insert` adds or replaces a value and returns `Option<V>`. The first insert of `"Blue"` returns `None`. A second insert of `"Blue"` with `25` returns `Some(10)` and leaves the stored value `25`. The language returns the previous value so that a program can see whether the key was new.

Inserting a `String` key moves that `String` into the map. Using the original binding afterward is `E0382`. Ownership of that move is taught in Chapter 02. This subchapter can insert string literals as keys, or look up a `String` key through `get`.

A reader who inserts a `String` key and then uses that `String` should expect `E0382`.

### Reading a hash map

`get` takes a reference to a key and returns `Option<&V>`. A `HashMap<String, i32>` accepts `get("Blue")` and `get(&team_name)`. A missing key returns `None`. The language needs `get` when a key may be absent.

```rust
match scores.get("Blue") {
    Some(score) => println!("{score}"),
    None => println!("missing"),
}
```

`copied` turns `Option<&i32>` into `Option<i32>`. `contains_key` reports whether the key is present. `remove` deletes a key and returns `Option<V>` of the removed value.

Indexing a hash map with `scores["Blue"]` yields the value. A missing key panics with `no entry found for key`. `get` is the form that returns `Option` when the key may be absent. A reader who writes `scores["Yellow"]` when `"Yellow"` is absent should expect that runtime panic.

`len` and `is_empty` report the number of pairs.

`for (key, value) in &scores` visits each pair. Hash map iteration order is arbitrary. Print a looked-up value, a length, or each pair, and do not depend on a particular order. A reader who compares printed hash-map output against insertion order should expect the printed order to differ from insertion order.

### Updating a hash map from the current value

`entry` looks up a key and `or_insert` supplies a value when the key is missing. The result is a mutable reference to the stored value. The language needs this form so that a count can be incremented without a separate get-and-insert pair.

```rust
let count = counts.entry("daily-load").or_insert(0);
*count += 1;
```

The first call inserts `0` and then increments it to `1`. A later call finds the existing value and increments it again. The `Occupied` and `Vacant` entry variants are taught in Chapter 04.

The compiler checks that `entry` is used on a mutable map, and that the inserted value has the map’s value type. A wrong value type is `E0308`.

### Hash sets

A `HashSet<T>` stores unique values. It is a hash map that keeps only keys. Create one with `HashSet::new` after `use std::collections::HashSet`. Without that import, the compiler reports `E0433`. The language needs a set when the question is membership: has this name already been seen?

```rust
use std::collections::HashSet;

let mut seen = HashSet::new();
println!("{}", seen.insert("daily-load"));
println!("{}", seen.insert("daily-load"));
println!("{}", seen.contains("daily-load"));
```

The first `insert` returns `true`. The second insert of the same value returns `false` and leaves one copy in the set. `contains` reports presence. `remove` returns `true` when the value was present. `len` and `is_empty` report the size.

A reader who expects a second `insert` of the same value to grow `len` should expect `insert` to return `false` and `len` to stay unchanged.

Set operations such as `union` and `intersection` return iterators. Those iterators are taught in Chapter 04. `BTreeSet` is also taught in Chapter 04.

## Syntax and semantics

A collection is created, then updated, then read. The compiler checks element types, key types, mutability, and imports. Runtime indexing of a missing vector position or hash-map key panics.

```rust
use std::collections::{HashMap, HashSet};

let mut batch = Vec::new();
batch.push(128);
batch.push(64);

let mut counts = HashMap::new();
counts.insert("daily-load", batch.len());

let mut seen = HashSet::new();
seen.insert("daily-load");
```

The compiler rejects an empty `Vec::new()` whose element type is unknown with `E0282`. It rejects `push` on an immutable vector with `E0596`. It rejects mixed `vec!` elements with `E0308`. It rejects `HashMap` or `HashSet` without a `use` with `E0433`. It rejects a vector index of type `i32` with `E0277`. It rejects a `push` while a live element reference is still used with `E0502`. It rejects use of a `String` after that `String` was inserted as a hash-map key with `E0382`.

Useful commands while studying collections:

```console
cargo fmt
cargo check
cargo run
```

Call `Vec::new()` with no type and no later `push`, `push` onto an immutable vector, write `vec![1, true]`, use `HashMap` without `use`, index a vector past its length, or index a hash map with a missing key, then read the compiler or runtime result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) creates a vector with `vec!` and prints its length and first element.
- [`02-progressive.rs`](examples/02-progressive.rs) combines `Vec` push, `get`, and `for` with `HashMap` insert and `get`, `HashSet` membership, and the types and control flow from 01.04 through 01.09.
- [`03-engineering.rs`](examples/03-engineering.rs) collects a batch of record sizes in a `Vec`, counts jobs in a `HashMap`, and records seen job names in a `HashSet`.

Read the theory first, then compile and run each example. Push onto an immutable vector, omit the `HashMap` import, index a vector past its length, or insert a duplicate hash-set value and print the `insert` result, and read the output.

## Common mistakes

- **Creating `Vec::new()` with no known element type.** Add a type such as `Vec<i32>`, or push a value so the type can be inferred.
- **Pushing onto an immutable vector.** Write `let mut`. `E0596` names the immutable binding.
- **Mixing element types in one vector.** Every element of `Vec<T>` has type `T`.
- **Indexing a vector with a missing position.** A runtime index panics. Use `get` when the index may be absent.
- **Indexing a vector with `i32`.** The index type is `usize`.
- **Using `HashMap` or `HashSet` without `use`.** Import `std::collections::HashMap` or `std::collections::HashSet`.
- **Expecting a hash map or hash set to print in insertion order.** Iteration order is arbitrary. Look up a key, or print the length, when order matters to the check.
- **Indexing a hash map with a missing key.** `scores["Yellow"]` panics. Use `get` when the key may be absent.
- **Inserting a `String` key and using that `String` afterward.** The map owns the inserted `String`. Insert a literal, look the value up, or wait for the ownership rules in Chapter 02.
- **Calling `push` while a reference to an element is still in use.** Finish with the reference first. The borrowing rules are taught in Chapter 02.
- **Expecting a second `HashSet::insert` of the same value to grow the set.** The second insert returns `false` and leaves `len` unchanged.

## Engineering applications

Collections show up in ordinary program data:

- A batch of record sizes is stored in a `Vec<u32>` and walked with `for`.
- `push` accepts the next size. `pop` removes the last size.
- `get` reports a missing index without panicking.
- A job name maps to a processed count in a `HashMap`.
- `entry` and `or_insert` increment that count.
- A `HashSet` records job names that have already been seen.
- A function that reads the batch takes `&[u32]` and accepts `&counts` from a `Vec<u32>`.

Chapter 01.10 of `rs-runframe` keeps a small list of names or steps. That step produces tag `v1.10.0`. The program uses that list while printing startup information.

## Summary

- `Vec<T>` is a growable sequence of one element type. `vec!`, `push`, `pop`, indexing, `get`, `len`, and `for` over `&` are the usual operations.
- A missing vector index panics. `get` returns `Option`.
- `HashMap<K, V>` stores one value per key. Import it from `std::collections`. `insert`, `get`, `contains_key`, `remove`, and `len` are the usual operations. Iteration order is arbitrary.
- `HashSet<T>` stores unique values. `insert` returns `false` when the value is already present. `contains` tests membership.
- `Vec` is in the prelude. `HashMap` and `HashSet` need `use`. Other collections, iterators, and the full entry API are taught in Chapter 04.
