# Progressive: Clippy, local docs, and cargo fix

This example runs Clippy, opens local documentation, and applies a compiler suggestion with `cargo fix`. It builds on formatting a package.

Create a scratch package outside this repository:

```console
cargo new tools_lint --vcs none
cd tools_lint
```

Replace `src/main.rs` with:

```rust
fn main() {
    let mut x = 3.1415;
    let r = 8.0;
    println!("the area of the circle is {}", x * r * r);
}
```

Run Clippy:

```console
cargo clippy
```

Expected result:

- Clippy reports `clippy::approx_constant` for `3.1415`.
- That lint is in the default `clippy::all` group and is denied.

Open the local standard-library documentation and look up a constant:

```console
rustup doc --std
rustup doc std::f64::consts::PI
```

Then apply the compiler’s unused-`mut` suggestion:

```console
cargo build
cargo fix --allow-no-vcs
```

Expected result:

- `cargo build` warns that `x` does not need to be mutable.
- `cargo fix --allow-no-vcs` rewrites `let mut x` to `let x`.
- `--allow-no-vcs` is required here because the scratch package was created with `--vcs none`.

Replace the approximate value with `std::f64::consts::PI`, then run `cargo clippy` again. Clippy accepts the corrected program.

If `cargo clippy` is not found, add the component with `rustup component add clippy`.

Remove the scratch directory when finished.
