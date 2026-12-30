# Minimal: build with the default debug profile

This example builds a package with the default `dev` profile and inspects the debug binary. It uses the Cargo workflow from Chapter 00.03.

Create a scratch directory outside this repository, then enter it.

Windows PowerShell:

```powershell
mkdir $env:TEMP\compile-minimal
cd $env:TEMP\compile-minimal
```

Linux and macOS:

```console
mkdir -p /tmp/compile-minimal
cd /tmp/compile-minimal
```

Create the package and check it:

```console
cargo new compile_dev --vcs none
cd compile_dev
cargo check
```

Expected result:

- `cargo check` uses the `dev` profile and reports that the package compiles.
- The command checks the crate without writing a final executable.

Build and run the debug binary:

```console
cargo build
cargo run
```

Expected result:

- Cargo reports the `dev` profile as unoptimized with debuginfo.
- `cargo build` writes the binary under `target/debug/`: `compile_dev` on Linux and macOS, `compile_dev.exe` on Windows.
- `cargo run` builds with the same `dev` profile and prints `Hello, world!`.
- A second `cargo build` with unchanged source reuses the previous result.

Then run:

```console
cargo build --verbose
```

`--verbose` prints the `rustc` invocation Cargo uses for the crate root `src/main.rs`.

Remove the scratch directory when finished.
