# Minimal: format, check, test, and run

This example runs format, check, test, and run on a generated library package with a small binary. It uses Cargo, the library layout, and rustfmt from Chapter 00.03, Chapter 00.04, and Chapter 00.05.

Create a scratch directory outside this repository, then enter it.

Windows PowerShell:

```powershell
mkdir $env:TEMP\workflow-minimal
cd $env:TEMP\workflow-minimal
```

Linux and macOS:

```console
mkdir -p /tmp/workflow-minimal
cd /tmp/workflow-minimal
```

Create a library package:

```console
cargo new workflow_min --lib --vcs none
cd workflow_min
```

The generated `src/lib.rs` includes `add` and a unit test named `it_works`. A library package has no default binary. Add `src/main.rs`:

```rust
fn main() {
    println!("{}", workflow_min::add(2, 2));
}
```

Run the first part of the daily loop:

```console
cargo fmt --check
cargo check
cargo test
cargo run
```

Expected result:

- `cargo fmt --check` succeeds on the generated and added source.
- `cargo check` confirms that the library and the binary compile.
- `cargo test` runs `tests::it_works`, reports that the test passed, and reports `0` documentation tests.
- `cargo run` prints `4`.
- The debug binary is written under `target/debug/`.

Then run:

```console
cargo build
```

`cargo build` produces the artifact without running it. `cargo run` is the command that builds and executes the binary.

Remove the scratch directory when finished.
