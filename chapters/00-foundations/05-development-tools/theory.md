# Development tools

## Introduction

A Rust toolchain includes more than the compiler and Cargo. The same installation provides a formatter, a linter, a language server, a fixer for machine-applicable suggestions, local documentation, and debugger wrappers. Those tools keep a package readable, catch common mistakes, and make the compiler’s advice usable while the program is being written.

This subchapter covers rustfmt, Clippy lint groups, rust-analyzer, rustfix, local documentation, and debugger orientation. Chapter 00.02 installed the toolchain and its components. Chapter 00.06 covers compiler diagnostics and debug versus release profiles. Chapter 00.07 covers rustdoc and documentation comments. Chapter 00.08 turns these tools into a daily loop.

Chapter 00.04 described package layout. This subchapter describes the local tools that work on that layout.

## Core theory

### rustfmt

`rustfmt` formats Rust source according to the community style. `cargo fmt` is the Cargo interface to that formatter. It rewrites the package’s Rust files in place.

```console
cargo fmt
cargo fmt --check
```

`cargo fmt` changes layout: indentation, wrapping, and import order. It leaves program meaning unchanged. `cargo fmt --check` reports whether the files already match that style and exits with a non-zero status when they do not.

The default profile from 00.02 includes the `rustfmt` component. A project can place `rustfmt.toml` or `.rustfmt.toml` next to the manifest when it needs a documented formatting option. Stable options are enough for ordinary packages. Unstable rustfmt options require a nightly toolchain.

A shared formatter removes style arguments from review. The repository accepts the formatted result as the source of truth.

### Clippy and lint groups

Clippy is a collection of lints that sit above `rustc`. It reports common mistakes, suspicious code, needless complexity, and non-idiomatic style.

```console
cargo clippy
```

The default Clippy run uses the `clippy::all` group. That group collects the lints that are on by default:

| Group | What it reports | Default level |
|---|---|---|
| `clippy::correctness` | Code that is wrong or useless | deny |
| `clippy::suspicious` | Code that is most likely wrong or useless | warn |
| `clippy::style` | Code that can be written more idiomatically | warn |
| `clippy::complexity` | Code that does something simple in a complex way | warn |
| `clippy::perf` | Code that can be written to run faster | warn |

Allow-by-default groups exist for stricter or more specialized checks:

| Group | What it contains | Default level |
|---|---|---|
| `clippy::pedantic` | Stricter lints that can produce false positives | allow |
| `clippy::restriction` | Lints that forbid selected language or library features | allow |
| `clippy::nursery` | New lints still under development | allow |
| `clippy::cargo` | Lints for `Cargo.toml` | allow |

`clippy::restriction` is enabled one lint at a time. The whole group can reject ordinary, reasonable code and can contradict other Clippy lints.

Lint levels can be changed on the command line or in source:

```console
cargo clippy -- -W clippy::pedantic
```

```rust
#![allow(clippy::style)]
```

A correctness lint is fixed. A style lint can be allowed locally when the project has a documented reason. CI often treats remaining warnings as errors.

`cargo clippy --fix` applies Clippy suggestions that are machine-applicable.

### rust-analyzer

`rust-analyzer` is the language server for Rust. An editor that speaks the Language Server Protocol uses it for go-to-definition, find-all-references, completions, refactorings, and inline diagnostics.

The server needs three things: a `rust-analyzer` binary, an editor with LSP support, and the standard-library source. Visual Studio Code’s rust-analyzer extension bundles the binary. Other editors use the binary from `rustup`:

```console
rustup component add rust-analyzer
rustup component add rust-src
```

`rust-analyzer` can format through rustfmt and can show diagnostics from `rustc` and Clippy. It reports the same package that Cargo builds. A missing `Cargo.toml`, a wrong crate root, or an undeclared module still fails the same way as a command-line build.

The editor is a client. The compiler remains the authority on whether the program is valid.

### rustfix

`rustfix` applies compiler suggestions that have a clear correction. The learner uses it through Cargo:

```console
cargo fix
```

`cargo fix` runs a check, applies machine-applicable rustc suggestions, and leaves remaining warnings on the terminal. A typical case is an unused `mut`:

```rust
fn main() {
    let mut x = 42;
    println!("{x}");
}
```

The compiler warns that `x` does not need to be mutable. `cargo fix` rewrites that binding to `let x = 42;`.

By default, `cargo fix` expects a version-control working tree with no uncommitted changes, so the rewrite can be reviewed as a diff. `--allow-dirty` and `--allow-no-vcs` exist for scratch packages.

`cargo fix --edition` prepares source for the next edition. The `edition` field in `Cargo.toml` is still updated by hand afterwards. Edition migration belongs with the edition rules from 00.02; this subchapter uses `cargo fix` as the tool that applies compiler suggestions.

### Local documentation

A default toolchain includes `rust-docs`, a local copy of the official documentation. `rustup doc` opens that copy in a browser.

```console
rustup doc
rustup doc --book
rustup doc --std
rustup doc --cargo
rustup doc std::vec::Vec
```

The local set includes The Rust Programming Language, the standard library API, the Cargo Book, the Clippy Book, and the other official books shipped with the toolchain. `--path` prints the filesystem location. If the `rust-docs` component is missing, `rustup component add rust-docs` installs it.

Local documentation for the current package is a separate command:

```console
cargo doc --open
```

`cargo doc` writes HTML under `target/doc` for the package and its dependencies, using the versions recorded for that build. rustdoc, documentation comments, and doctests are covered in 00.07. The tool fact that matters now is that both the toolchain docs and the package docs can be opened without leaving the machine.

`rustc --explain E0004` prints the extended explanation for a compiler error code.

### Debugger orientation

A debug build contains the information a debugger needs to map machine code back to source lines and local variables. Cargo’s default `dev` profile produces that kind of build under `target/debug/`. Debug and release profiles are covered in 00.06.

Rust toolchains ship wrappers that start a system debugger with Rust pretty-printers loaded:

- `rust-lldb` wraps LLDB
- `rust-gdb` wraps GDB

The wrappers do not install GDB or LLDB. Those debuggers come from the operating system or from a separate package. On Windows, `rust-lldb` is the usual wrapper. An editor debugger uses the same debug binary and the same debug information.

A first debugging session has a small shape:

1. Build the package with `cargo build`
2. Start the wrapper on the debug binary, for example `rust-lldb target/debug/hello_world`
3. Set a breakpoint, run the program, inspect the stack and local values

This subchapter is orientation. Daily development still starts with the compiler, tests, rustfmt, and Clippy. The debugger is the tool for inspecting a running or crashed program when those checks are not enough.

## Syntax and semantics

These tools operate on a Cargo package. They read the same manifest, crate roots, and source files as `cargo build`.

Useful commands:

```console
cargo fmt
cargo fmt --check
cargo clippy
cargo clippy --fix
cargo fix
rustup doc --std
cargo doc --open
rustc --explain E0425
```

`cargo fmt` needs parseable source. `cargo clippy` and `cargo fix` need code that `cargo check` can analyze. A package that does not compile is fixed first; the linter and fixer then have a program to inspect.

Clippy and rustfmt are toolchain components. If `cargo clippy` reports that the command is missing, the `clippy` component is added with `rustup component add clippy`. The same pattern applies to `rustfmt`.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) formats a package with `cargo fmt` and checks the result with `cargo fmt --check`.
- [`02-progressive.md`](examples/02-progressive.md) runs Clippy, opens local documentation, and applies a compiler suggestion with `cargo fix`.
- [`03-engineering.md`](examples/03-engineering.md) uses rust-analyzer together with format, lint, local docs, and a debug build ready for a debugger.

Read the theory first, then run each example. Change one line, rerun the tool, and observe whether the tool rewrites the source, reports a lint, or leaves the program unchanged.

## Common mistakes

- **Formatting by hand.** `cargo fmt` is the style authority. Manual wrapping drifts as soon as the next edit lands.
- **Treating Clippy as optional decoration.** Correctness lints deny the build. Suspicious and complexity lints usually point at code that should be rewritten.
- **Enabling `clippy::restriction` as a whole group.** Those lints are selected one at a time.
- **Expecting rust-analyzer to replace Cargo.** The editor reports and navigates. `cargo build`, `cargo test`, and `cargo clippy` remain the package checks.
- **Running `cargo fix` on unrelated uncommitted edits.** The command rewrites source. A clean working tree keeps the fix reviewable.
- **Looking only at online docs.** `rustup doc` opens the documentation that matches the installed toolchain. `cargo doc --open` opens the docs for the package and the dependency versions it actually built.
- **Debugging a release binary by default.** A debug build under `target/debug/` keeps source mapping and local variables available. Profile details belong to 00.06.

## Engineering applications

A local Rust workflow uses these tools together:

- Every commit is formatted with `cargo fmt`. CI can run `cargo fmt --check`.
- `cargo clippy` runs with the default groups, and selected extra lints are enabled by name.
- The editor uses rust-analyzer for navigation and inline diagnostics.
- `cargo fix` applies compiler suggestions during edition updates and warning cleanup.
- `rustup doc` and `cargo doc --open` are the first places to look up an API.
- A debug build is what a debugger loads when a test failure or crash needs inspection.

`rs-runframe` uses the same local tools. Later project work formats, lints, and documents that package with the commands in this subchapter.

## Summary

- `cargo fmt` applies the community style. `cargo fmt --check` verifies it.
- Clippy lint groups range from deny-by-default correctness checks to allow-by-default restriction lints.
- rust-analyzer gives the editor language-server features backed by the same package Cargo builds.
- `cargo fix` applies machine-applicable compiler suggestions.
- `rustup doc` opens toolchain documentation. `cargo doc --open` opens package documentation.
- `rust-lldb` and `rust-gdb` start a system debugger on a debug build.
