# Engineering: compare debug and release builds

This example compares debug and release builds, including integer overflow behavior. Later project work uses the same split: `dev` for iteration, `release` for an optimized binary.

Create a scratch package outside this repository:

```console
cargo new compile_overflow --vcs none
cd compile_overflow
```

Replace `src/main.rs` with a program that adds 1 to the largest `u8` value:

```rust
fn main() {
    let mut count: u8 = 255;
    count += 1;
    println!("{count}");
}
```

Build and run both profiles:

```console
cargo run
cargo run --release
```

Expected result:

- `cargo run` uses the `dev` profile, writes `target/debug/`, and the program panics with `attempt to add with overflow`.
- `cargo run --release` uses the `release` profile, writes `target/release/`, and prints `0`.
- Cargo reports the debug build as unoptimized with debuginfo and the release build as optimized.
- The same source has two runtime results because the default `dev` profile enables overflow checks and the default `release` profile disables them.

The Book treats relying on that wrapping as an error. Integer types and wrapping methods belong to Chapter 01. The profile fact here is that debug and release builds can differ at runtime.

To keep overflow checks in a release build, add this table to `Cargo.toml`:

```toml
[profile.release]
overflow-checks = true
```

Run `cargo run --release` again. The release binary now panics on the same overflow.

A release build used for shipping or timing still starts from `cargo build --release`. Profile overrides belong in the workspace-root manifest.

Remove the scratch directory when finished.
