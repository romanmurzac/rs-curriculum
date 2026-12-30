# Progressive: restore a broken loop

This example breaks formatting, a test, and a Clippy lint, then restores the loop. It builds on the first workflow example.

Create a scratch package outside this repository:

```console
cargo new workflow_loop --lib --vcs none
cd workflow_loop
```

Replace `src/lib.rs` with poorly formatted source:

```rust
pub fn add(left:u64,right:u64)->u64{
left+right
}

#[cfg(test)]
mod tests{
use super::*;
#[test]
fn it_works(){
let result=add(2,2);
assert_eq!(result,4);
}
}
```

Check formatting:

```console
cargo fmt --check
```

Expected result: `cargo fmt --check` reports that `src/lib.rs` is not formatted and exits with a non-zero status.

Format, then confirm:

```console
cargo fmt
cargo fmt --check
```

The source now matches the community style.

Break the generated test on purpose. In `it_works`, change `assert_eq!(result, 4);` to `assert_eq!(result, 5);`. Then run:

```console
cargo test
```

Expected result: `tests::it_works` fails because `add(2, 2)` equals `4`. Restore `assert_eq!(result, 4);`.

Add a function that uses an approximate constant:

```rust
pub fn circle_area(radius: f64) -> f64 {
    let pi = 3.1415;
    pi * radius * radius
}
```

Run:

```console
cargo check
cargo clippy
```

Expected result:

- `cargo check` accepts the crate.
- `cargo clippy` reports `clippy::approx_constant` for `3.1415`.

Replace `3.1415` with `std::f64::consts::PI`, then run the restored loop:

```console
cargo fmt
cargo check
cargo clippy
cargo test
```

Expected result:

- Clippy no longer reports `approx_constant`.
- `cargo test` reports that `tests::it_works` passed.
- The package has no binary, so this example stops at test. A later example adds `cargo run`.

Remove the scratch directory when finished.
