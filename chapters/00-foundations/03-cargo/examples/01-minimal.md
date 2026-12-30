# Minimal: create and run a Cargo package

This example creates a package with Cargo and runs it. It uses the toolchain from Chapter 00.02.

Create a scratch directory outside this repository, then enter it.

Windows PowerShell:

```powershell
mkdir $env:TEMP\cargo-minimal
cd $env:TEMP\cargo-minimal
```

Linux and macOS:

```console
mkdir -p /tmp/cargo-minimal
cd /tmp/cargo-minimal
```

Create and run the package:

```console
cargo new hello_world --vcs none
cd hello_world
cargo run
```

Expected result:

- Cargo creates `Cargo.toml` and `src/main.rs`.
- `cargo run` compiles the package and prints `Hello, world!`.
- The binary is written under `target/debug/`, not next to the source.

Then run:

```console
cargo check
cargo build
```

`cargo check` confirms that the package compiles. `cargo build` produces the executable without running it.

Remove the scratch directory when finished.
