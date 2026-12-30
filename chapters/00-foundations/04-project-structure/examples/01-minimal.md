# Minimal: inspect a binary package layout

This example creates a binary package and inspects the files Cargo expects. It uses the Cargo workflow from Chapter 00.03.

Create a scratch directory outside this repository, then enter it.

Windows PowerShell:

```powershell
mkdir $env:TEMP\layout-minimal
cd $env:TEMP\layout-minimal
```

Linux and macOS:

```console
mkdir -p /tmp/layout-minimal
cd /tmp/layout-minimal
```

Create the package and run it:

```console
cargo new layout_bin --vcs none
cd layout_bin
cargo run
```

Expected result:

- Cargo creates `Cargo.toml` and `src/main.rs`.
- `src/main.rs` is the binary crate root. The binary name is `layout_bin`.
- `cargo run` compiles the package, writes the binary under `target/debug/`, and prints `Hello, world!`.
- `Cargo.lock` appears after that first successful build.

List the package root and `src/`. The manifest and source sit in the conventional places from the theory. `target/` is generated output.

Then run:

```console
cargo build
```

`cargo build` reuses the same crate root and the same output directory.

Remove the scratch directory when finished.
