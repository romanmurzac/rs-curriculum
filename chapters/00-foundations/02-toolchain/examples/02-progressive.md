# Progressive: inspect channels, components, and targets

This example uses the installed toolchain to list channels, components, and targets. It builds on the version checks from the minimal example.

Run:

```console
rustup toolchain list
rustup component list --installed
rustup target list --installed
rustc --version --verbose
```

Expected result:

- `rustup toolchain list` includes at least one installed toolchain, usually `stable`.
- The default profile installs `rustc`, `cargo`, `rust-std`, `rust-docs`, `rustfmt`, and `clippy`.
- `rustup target list --installed` includes the host target.
- `rustc --version --verbose` prints the compiler version, host triple, and related build information.

Then inspect, without installing extra channels yet:

```console
rustup show
```

`rustup show` reports which toolchain is active and why it was chosen. After these commands, change nothing else and confirm that the active toolchain is still the default one.
