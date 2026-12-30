# Engineering: editor, checks, docs, and a debug build

This example uses rust-analyzer together with format, lint, local docs, and a debug build ready for a debugger. Later project work uses the same local tools on `rs-runframe`.

Create a scratch package outside this repository:

```console
cargo new tools_dev --vcs none
cd tools_dev
```

Open that directory in an editor that supports the Language Server Protocol. Visual Studio Code uses the rust-analyzer extension. Other editors need the language server and the standard-library source:

```console
rustup component add rust-analyzer
rustup component add rust-src
```

Wait until rust-analyzer finishes loading the package. Use go-to-definition on `println` or on `main`, then confirm that the editor reports the same crate root Cargo builds: `src/main.rs`.

Run the local checks:

```console
cargo fmt --check
cargo clippy
cargo build
cargo doc --open
```

Expected result:

- `cargo fmt --check` succeeds on the generated package.
- `cargo clippy` reports no default lints.
- `cargo build` writes a debug binary under `target/debug/`.
- `cargo doc --open` builds HTML under `target/doc` and opens it in a browser.

Prepare a debugger session on that debug binary.

Windows:

```console
rust-lldb target\debug\tools_dev.exe
```

Linux and macOS:

```console
rust-lldb target/debug/tools_dev
```

`rust-gdb` is the GDB wrapper on platforms where GDB is available. The wrappers need LLDB or GDB installed on the machine. In the debugger, set a breakpoint on `main`, run the program, and inspect the stack.

The editor, Cargo, and the debugger all use the same package and the same debug build.

Remove the scratch directory when finished.
