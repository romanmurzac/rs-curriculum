# Minimal: document a public function

This example documents a public function and opens the generated HTML with `cargo doc --open`. It uses the library layout from Chapter 00.04.

Create a scratch directory outside this repository, then enter it.

Windows PowerShell:

```powershell
mkdir $env:TEMP\docs-minimal
cd $env:TEMP\docs-minimal
```

Linux and macOS:

```console
mkdir -p /tmp/docs-minimal
cd /tmp/docs-minimal
```

Create a library package:

```console
cargo new docs_fn --lib --vcs none
cd docs_fn
```

Replace `src/lib.rs` with:

```rust
fn increment(x: i32) -> i32 {
    x + 1
}

/// Adds one to the number given.
pub fn add_one(x: i32) -> i32 {
    increment(x)
}
```

Build and open the documentation:

```console
cargo doc --open
```

Expected result:

- `cargo doc` writes HTML under `target/doc`.
- `--open` opens the crate documentation in a browser.
- The crate page for `docs_fn` lists the public function `add_one`.
- The `add_one` page shows the summary `Adds one to the number given.`
- The private function `increment` is omitted. rustdoc documents publicly reachable items by default.

Then run:

```console
cargo doc --no-deps
```

`--no-deps` documents only the local package.

Remove the scratch directory when finished.
