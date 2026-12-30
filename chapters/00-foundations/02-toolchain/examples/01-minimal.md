# Minimal: verify the toolchain

This example checks that `rustup`, `rustc`, and Cargo are installed and reports the active toolchain.

Run these commands in a new shell after installing Rust:

```console
rustup --version
rustc --version
cargo --version
rustup show
```

Expected result:

- Each `--version` command prints a version string.
- `rustc --version` looks like `rustc x.y.z (commit date)`.
- `rustup show` names the active toolchain and the host platform.

If a command is not found, the Cargo `bin` directory is missing from `PATH`, or the shell was not restarted after installation.

On Windows the default host is an MSVC target such as `x86_64-pc-windows-msvc`.
