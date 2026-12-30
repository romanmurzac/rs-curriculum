# Progressive: crate docs, standard library pages, and a doctest

This example adds crate-level documentation, reads a standard library page, and runs the example as a doctest. It builds on documenting a public function.

Create a scratch package outside this repository:

```console
cargo new docs_lib --lib --vcs none
cd docs_lib
```

Replace `src/lib.rs` with:

````rust
//! A small library that adds one to a number.

/// Adds one to the number given.
///
/// # Examples
///
/// ```
/// let arg = 5;
/// let answer = docs_lib::add_one(arg);
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}
````

Build the documentation and run the doctest:

```console
cargo doc --open
cargo test --doc
```

Expected result:

- The crate front page shows the `//!` summary above the public items.
- The `add_one` page shows the `# Examples` section.
- `cargo test --doc` runs the documentation example and reports that the doctest passed.
- The example can call `docs_lib::add_one` because rustdoc injects the library crate into the doctest.

Open the local standard library documentation and look up a type:

```console
rustup doc --std
rustup doc std::vec::Vec
```

On the `std` crate page, use search or the module list. On the `Vec` page, read the summary, the public signature, the examples, and the method list. The Source link opens the implementation.

Then break the example on purpose:

````rust
/// ```
/// let arg = 5;
/// let answer = docs_lib::add_one(arg);
/// assert_eq!(7, answer);
/// ```
````

Run `cargo test --doc` again. The doctest fails because the example and the function no longer agree. Restore `assert_eq!(6, answer);` afterwards.

Remove the scratch directory when finished.
