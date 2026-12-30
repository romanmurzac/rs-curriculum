# Minimal: format a package with rustfmt

This example formats a Cargo package with `cargo fmt` and checks the result with `cargo fmt --check`. It uses the Cargo workflow from Chapter 00.03.

Create a scratch directory outside this repository, then enter it.

Windows PowerShell:

```powershell
mkdir $env:TEMP\tools-minimal
cd $env:TEMP\tools-minimal
```

Linux and macOS:

```console
mkdir -p /tmp/tools-minimal
cd /tmp/tools-minimal
```

Create the package:

```console
cargo new tools_fmt --vcs none
cd tools_fmt
```

Replace `src/main.rs` with poorly formatted source:

```rust
fn main(){
println!("Hello, world!");
}
```

Check and then format:

```console
cargo fmt --check
cargo fmt
cargo fmt --check
```

Expected result:

- The first `cargo fmt --check` reports that `src/main.rs` is not formatted and exits with a non-zero status.
- `cargo fmt` rewrites the file to the community style, including indentation and spacing.
- The second `cargo fmt --check` succeeds.
- The program still prints `Hello, world!` when run with `cargo run`.

`cargo fmt` changes layout. It leaves program meaning unchanged.

Remove the scratch directory when finished.
