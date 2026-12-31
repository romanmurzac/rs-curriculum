# 01.10 - References

These sources support the collections introduction. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Common Collections"
https://doc.rust-lang.org/book/ch08-00-common-collections.html
Used for collections as heap-allocated groups of values whose length can grow or shrink, and for vectors and hash maps as two of the collections used often in Rust programs. Strings as collections were taught in 01.05.

The Rust Programming Language, "Storing Lists of Values with Vectors", sections "Creating a New Vector", "Updating a Vector", "Reading Elements of Vectors", "Iterating Over the Values in a Vector", and "Dropping a Vector Drops Its Elements"
https://doc.rust-lang.org/book/ch08-01-vectors.html
Used for `Vec::new`, `vec!`, `push`, indexing, `get`, the panic on a missing index, `for` over `&v` and `&mut v`, and `pop`. The `E0502` error when `push` runs while an element reference is still used is part of the same section. Borrowing rules are taught in Chapter 02. Storing mixed types in a vector with an enum is taught in Chapter 03.

The Rust Programming Language, "Storing Keys with Associated Values in Hash Maps", sections "Creating a New Hash Map", "Accessing Values in a Hash Map", "Managing Ownership in Hash Maps", "Updating a Hash Map", and "Hashing Functions"
https://doc.rust-lang.org/book/ch08-03-hash-maps.html
Used for `use std::collections::HashMap`, `insert`, `get`, `copied`, iteration in arbitrary order, overwrite on a repeated key, `entry` with `or_insert`, and the default SipHash hasher. Ownership of moved `String` keys is taught in Chapter 02. Custom hashers and the `Occupied` and `Vacant` entry variants are taught in Chapter 04.

The Rust Programming Language, "The Slice Type", section "Other Slices"
https://doc.rust-lang.org/book/ch04-03-slices.html
Used for `&[T]` as a view of a sequence. A function that takes `&[T]` accepts `&counts` from a `Vec<T>`. Functions that take slices were taught in 01.08.

The Standard Library, module `std::collections`, sections "When Should You Use Which Collection?" and "Capacity Management"
https://doc.rust-lang.org/std/collections/index.html
Used for `Vec`, `HashMap`, and `HashSet` as the usual sequence, map, and set, for `with_capacity` and `capacity`, and for the note that `Vec` and `HashMap` cover most storage needs. `VecDeque`, `BTreeMap`, `BTreeSet`, `LinkedList`, and `BinaryHeap` are taught in Chapter 04. The "Entries" and "Iterators" sections of this module are taught in Chapter 04.

The Standard Library, `std::vec::Vec`, including `new`, `with_capacity`, `push`, `pop`, `len`, `capacity`, `clear`, `get`, `first`, `last`, and `contains`
https://doc.rust-lang.org/std/vec/struct.Vec.html
Used for the growable vector, `vec!` initialization, stack-style `push` and `pop`, length versus capacity, and reading elements.

The Standard Library, macro `vec!`
https://doc.rust-lang.org/std/macro.vec.html
Used for `vec![1, 2, 3]` and `vec![0; 3]`. The repeat form clones the element. `Rc` examples of that clone are taught in Chapter 04.

The Standard Library, `std::collections::HashMap`, including `new`, `insert`, `get`, `contains_key`, `remove`, `len`, and `entry`
https://doc.rust-lang.org/std/collections/struct.HashMap.html
Used for a hash map, the `Eq` and `Hash` requirement on keys, lookup by key, and `insert` returning the previous value. Custom key types are taught in Chapter 04.

The Standard Library, `std::collections::HashSet`, including `new`, `insert`, `contains`, `remove`, and `len`
https://doc.rust-lang.org/std/collections/struct.HashSet.html
Used for a hash set as a `HashMap` whose value is `()`, unique elements, and `insert` returning `false` when the value is already present.

The Standard Library, enum `std::collections::hash_map::Entry`, including `or_insert`
https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html
Used for `entry(key).or_insert(0)` and updating the stored value through the returned mutable reference. The `Occupied` and `Vacant` variants are taught in Chapter 04.

The Standard Library, module `std::prelude`
https://doc.rust-lang.org/std/prelude/index.html
Used for `Vec` as a prelude type. `HashMap` and `HashSet` are imported from `std::collections`.

The Standard Library, enum `std::option::Option`, including `copied`
https://doc.rust-lang.org/std/option/enum.Option.html
Used for `get` returning `Option`, `pop` returning `Option`, and `copied` when the element implements `Copy`. `Option` as an error-handling type is taught in Chapter 03.

The Standard Library, trait `std::marker::Copy`
https://doc.rust-lang.org/std/marker/trait.Copy.html
Used for `i32` values copied into a vector or hash map, and for `copied` on `Option<&i32>`. Ownership of moved values is taught in Chapter 02.

Rust By Example, "Vectors"
https://doc.rust-lang.org/rust-by-example/std/vec.html
Used for `vec!`, `push`, `len`, indexing, `pop`, a panic on an out-of-bounds index, `iter`, `enumerate`, and `iter_mut`. Collecting an iterator into a vector is taught in Chapter 04.

Rust By Example, "HashMap"
https://doc.rust-lang.org/rust-by-example/std/hash.html
Used for `HashMap::new`, `insert`, `get` returning `Option<&V>`, the previous value returned by a replacing `insert`, `remove`, and iteration in arbitrary order. The `Eq` and `Hash` requirement on keys is part of the same page.

Rust By Example, "HashSet"
https://doc.rust-lang.org/rust-by-example/std/hash/hashset.html
Used for a set of unique values, `insert` returning `false` for a duplicate, and `contains`. `union`, `difference`, `intersection`, and `symmetric_difference` are taught in Chapter 04. `BTreeSet` is also taught in Chapter 04.

rustc error codes, "E0282"
https://doc.rust-lang.org/error_codes/E0282.html
Used for `let v = Vec::new();` when the element type cannot be inferred.

rustc error codes, "E0596"
https://doc.rust-lang.org/error_codes/E0596.html
Used for `push` on a vector that is not declared `mut`.

rustc error codes, "E0308"
https://doc.rust-lang.org/error_codes/E0308.html
Used for a type mismatch, including `vec![1, true]`.

rustc error codes, "E0433"
https://doc.rust-lang.org/error_codes/E0433.html
Used for `HashMap::new()` or `HashSet::new()` without a `use` import.

rustc error codes, "E0277"
https://doc.rust-lang.org/error_codes/E0277.html
Used for a missing trait implementation, including indexing a vector with `i32`.

rustc error codes, "E0502"
https://doc.rust-lang.org/error_codes/E0502.html
Used for `push` while an immutable reference to a vector element is still used. Borrowing rules are taught in Chapter 02.

rustc error codes, "E0382"
https://doc.rust-lang.org/error_codes/E0382.html
Used for use of a `String` after that `String` was inserted as a hash-map key. Ownership of moved values is taught in Chapter 02.

## Books

Programming Rust, 2nd Edition, Chapter 3, "Fundamental Types", section "Vectors"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch03.html
Used for `Vec<T>` as a resizable heap array, `vec!`, `push`, `Vec::new`, `with_capacity`, `len`, and `capacity`.

Programming Rust, 2nd Edition, Chapter 16, "Collections", sections "Vec<T>", "Accessing Elements", "Iteration", "Growing and Shrinking Vectors", "HashMap<K, V> and BTreeMap<K, V>", "Entries", and "HashSet<T> and BTreeSet<T>"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch16.html
Used for vector access and growth, hash-map lookup, `entry`, and hash-set membership. `BTreeMap`, `BTreeSet`, `VecDeque`, and `BinaryHeap` are taught in Chapter 04.

Rust in Action, Chapter 2, "Language foundations", sections "Making lists of things with arrays, slices, and vectors" and "Vectors"
https://www.rustinaction.com/
Used for a growable vector, the extra bookkeeping compared with an array, and `Vec::with_capacity`.

Rust in Action, Chapter 7, "Files and storage", section "Working with keys and values with HashMap and BTreeMap"
https://www.rustinaction.com/
Used for creating a hash map, inserting pairs, and retrieving a value by key. `BTreeMap` and file-backed storage are taught later.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
