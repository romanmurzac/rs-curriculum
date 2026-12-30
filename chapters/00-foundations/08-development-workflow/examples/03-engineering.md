# Engineering: a full local loop

This example runs the full loop on a library plus binary, including `cargo fmt --check`, Clippy, tests, documentation, and a release run. Later project work uses the same loop on `rs-runframe`.

Create a scratch package outside this repository:

```console
cargo new workflow_app --lib --vcs none
cd workflow_app
```

Replace `src/lib.rs` with:

````rust
//! Integer helpers used by the workflow example.

/// Adds two numbers.
///
/// # Examples
///
/// ```
/// assert_eq!(workflow_app::add(2, 2), 4);
/// ```
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(add(2, 2), 4);
    }
}
````

Add `src/main.rs`:

```rust
fn main() {
    println!("{}", workflow_app::add(2, 2));
}
```

Add `tests/add.rs`:

```rust
use workflow_app::add;

#[test]
fn adds() {
    assert_eq!(add(2, 2), 4);
}
```

Run the full loop:

```console
cargo fmt
cargo fmt --check
cargo check
cargo clippy
cargo test
cargo build
cargo run
cargo doc --open
```

Expected result:

- `cargo fmt --check` succeeds.
- `cargo check` and `cargo clippy` report no errors and no default lints.
- `cargo test` runs the unit test `tests::it_works`, the integration test `adds`, and the `add` doctest.
- `cargo run` prints `4`.
- `cargo doc --open` builds HTML under `target/doc` and opens it in a browser. The crate page shows `add`.

Then run the release binary:

```console
cargo run --release
```

Expected result: Cargo builds with the `release` profile and prints `4`. Daily iteration stays on the default debug commands above.

A package change is complete when format, check, lint, test, run, and the needed documentation rebuild all succeed on the same source.

Remove the scratch directory when finished.
