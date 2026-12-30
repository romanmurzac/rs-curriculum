# Progressive: read a diagnostic and explain the error code

This example triggers a compiler error, reads the diagnostic, and opens `rustc --explain`. It builds on checking and building a package.

Create a scratch package outside this repository:

```console
cargo new compile_diag --vcs none
cd compile_diag
```

Replace `src/main.rs` with:

```rust
fn main() {
    println!("{count}");
}
```

Check the package:

```console
cargo check
```

Expected result:

- The compiler reports `error[E0425]`: cannot find value `count` in this scope.
- The diagnostic highlights `count` inside the format string.
- Cargo reports that `compile_diag` could not be compiled.
- No runnable binary is produced.

Open the extended explanation:

```console
rustc --explain E0425
```

The explanation describes an unresolved name and the usual corrections: define the name, spell it correctly, or import it.

Fix the program:

```rust
fn main() {
    let count = 1;
    println!("{count}");
}
```

Run `cargo check` again. The package compiles, and `cargo run` prints `1`.

Then observe a warning that still allows a successful build:

```rust
fn main() {
    let count = 1;
}
```

```console
cargo build
```

Expected result:

- The compiler warns that `count` is unused.
- The lint `unused_variables` is set to warn by default.
- The debug binary is still written under `target/debug/`.

Restore the version that prints `count` when finished with the warning.

Remove the scratch directory when finished.
