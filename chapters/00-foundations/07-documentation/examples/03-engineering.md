# Engineering: document a small library API

This example documents a small library API, keeps examples as doctests, and uses `#![deny(missing_docs)]`. Later project work documents public items the same way.

Create a scratch package outside this repository:

```console
cargo new docs_api --lib --vcs none
cd docs_api
```

Replace `src/lib.rs` with:

````rust
#![deny(missing_docs)]

//! Integer helpers for a small library API.

/// Adds one to the number given.
///
/// # Examples
///
/// ```
/// assert_eq!(docs_api::add_one(5), 6);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}

/// Doubles the number given.
///
/// # Examples
///
/// ```
/// assert_eq!(docs_api::double(4), 8);
/// ```
pub fn double(x: i32) -> i32 {
    x * 2
}
````

Build the documentation and run the doctests:

```console
cargo doc --open
cargo test --doc
```

Expected result:

- The crate page shows the `//!` summary and both public functions.
- Each function page shows its summary and a runnable example.
- `cargo test --doc` reports that both documentation tests passed.
- `#![deny(missing_docs)]` requires documentation on every public item.

Remove the `///` comments from `double`, including its example, then run:

```console
cargo build
```

Expected result: the build fails with `missing documentation for a function` for `double`. Restore the comments afterwards.

A library used by other crates keeps crate-level documentation, a summary on every public item, and examples that `cargo test --doc` can run.

Remove the scratch directory when finished.
