# Engineering: a two-package workspace

This example builds a small workspace with two members, one shared lock file, and a path dependency. Later project work uses the same workspace rules: related packages, one `Cargo.lock`, and one `target/` directory.

Create a scratch directory outside this repository, then enter it.

Windows PowerShell:

```powershell
mkdir $env:TEMP\layout-workspace
cd $env:TEMP\layout-workspace
```

Linux and macOS:

```console
mkdir -p /tmp/layout-workspace
cd /tmp/layout-workspace
```

Create a virtual workspace manifest named `Cargo.toml`:

```toml
[workspace]
members = ["adder", "add_one"]
resolver = "3"
```

Create the member packages from that directory:

```console
cargo new adder --vcs none
cargo new add_one --lib --vcs none
```

Replace `add_one/src/lib.rs` with:

```rust
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

Add a path dependency to `adder/Cargo.toml`:

```toml
[dependencies]
add_one = { path = "../add_one" }
```

Replace `adder/src/main.rs` with:

```rust
fn main() {
    let num = 10;
    println!("{} plus one is {}", num, add_one::add_one(num));
}
```

Build and run from the workspace root:

```console
cargo build
cargo run -p adder
```

Expected result:

- The workspace root contains one `Cargo.lock` and one `target/` directory.
- `adder` and `add_one` have their own `Cargo.toml` files.
- `cargo run -p adder` prints `10 plus one is 11`.
- Artifacts are written under the workspace `target/`, including when a command is run from a member directory.

Run `cargo build` from `adder/`. The binary still appears under the workspace `target/`.

Remove the path dependency from `adder/Cargo.toml`, rebuild, and observe that membership alone does not make `add_one` available to `adder`. Restore the dependency afterwards.

Remove the scratch directory when finished.
