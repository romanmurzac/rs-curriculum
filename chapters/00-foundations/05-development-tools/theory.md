# Development tools

## Introduction

A Rust toolchain includes more than the compiler and Cargo. The same installation provides a formatter, a linter, a language server, a fixer for machine-applicable suggestions, local documentation, and debugger wrappers. Those tools keep a package readable, catch common mistakes, and make the compiler’s advice usable while the program is being written.

This subchapter covers rustfmt, Clippy lint groups, rust-analyzer, rustfix, local documentation, and debugger orientation. Chapter 00.02 installed the toolchain and its components. Chapter 00.06 covers compiler diagnostics and debug versus release profiles. Chapter 00.07 covers rustdoc and documentation comments. Chapter 00.08 turns these tools into a daily loop.

Chapter 00.04 described package layout. This subchapter describes the local tools that work on that layout.

## Core theory

### What a local development tool is

A local development tool is a program that reads the same Cargo package the compiler builds and reports or rewrites something about that package besides the final binary. The compiler decides whether a crate is valid. A formatter, linter, language server, documentation generator, or debugger uses that valid crate, or a nearby failed check, to keep the source readable, to flag common mistakes, and to inspect a running program.

The toolchain needs these tools because a compiled program can still be hard to review, easy to write in a non-idiomatic way, and difficult to inspect after a crash. Cargo’s compiler commands from 00.03 answer whether the package builds. The tools in this subchapter answer how the source is laid out, which extra checks apply, where an API is documented, and how a debug binary can be examined line by line.

A small package uses these tools through Cargo or rustup commands. The editor can call the same tools through a language server. The tools check layout, lint groups, parseability, package identity, and, for a debugger, the presence of debug information. When a tool’s rule is broken, the learner sees a non-zero exit status, a lint report, a rewrite of the source, a missing-component error, or a debugger that cannot map machine code back to source.

### rustfmt

`rustfmt` is the official Rust formatter. It rewrites Rust source according to the community style described in the Rust Style Guide. Formatting is a layout rule: indentation, wrapping, spacing, and import order. The language still accepts unformatted source. The formatter exists so every package in the ecosystem can share one readable layout, and so review can discuss the program itself.

`cargo fmt` is the Cargo interface to that formatter. Cargo finds the package’s Rust files from the manifest and crate roots from 00.04, then hands those files to rustfmt. The command rewrites the files in place.

```console
cargo fmt
cargo fmt --check
```

A small command sequence makes the check concrete. After `cargo new`, the generated `src/main.rs` already matches the community style, so `cargo fmt --check` succeeds. If a learner writes `fn main(){` with no space and no indent, `cargo fmt` rewrites that file to the conventional layout. `cargo run` then still prints the same output, because rustfmt leaves program meaning unchanged.

The formatter checks that each Rust file parses. It then applies the configured style. `cargo fmt` writes the rewritten files. `cargo fmt --check` reports whether the files already match that style and exits with a non-zero status when they still need rewriting. A file that fails to parse is left for the compiler. rustfmt reports a parse error and leaves invalid syntax unformatted.

The default profile from 00.02 includes the `rustfmt` component. If `cargo fmt` reports that the command is missing, `rustup component add rustfmt` installs that component. A project can place `rustfmt.toml` or `.rustfmt.toml` next to the manifest when it needs a documented formatting option. Stable options are enough for ordinary packages. Unstable rustfmt options require a nightly toolchain. Using an unstable option on a stable toolchain fails the formatter configuration check.

A shared formatter removes style arguments from review. The repository accepts the formatted result as the source of truth. Chapter 00.08 puts `cargo fmt` and `cargo fmt --check` at the start of the daily loop.

The community style rustfmt applies is the readable layout later language chapters assume: consistent indentation, conventional spacing around tokens, and wrapped long lines. An unformatted file can still compile. `cargo run` then succeeds, and `cargo fmt --check` still fails. That split is why formatting is a tool check. The compiler’s validity check is a later, separate question.

### Clippy and lint groups

Clippy is a collection of lints that sit above `rustc`. A lint is a check with a configurable level: it can stay silent, warn, deny the build, or forbid later lowering of that level. Clippy reports common mistakes, suspicious code, needless complexity, and non-idiomatic style that the compiler’s own lints do not cover.

The language needs Clippy because many programs compile and still hide a likely bug, a needlessly complex shape, or a style the community treats as a mistake. `rustc` remains the authority on validity. Clippy inspects a crate the compiler can already analyze and adds those extra reports.

```console
cargo clippy
```

`cargo clippy` runs that lint collection on the current package. Clippy needs code that `cargo check` can analyze. A package that fails to compile is fixed first. After the compiler accepts the crate, Clippy prints lint names, source spans, and suggestions.

The default Clippy run uses the `clippy::all` group. That group collects the lints that are on by default:

| Group | What it reports | Default level |
|---|---|---|
| `clippy::correctness` | Code that is wrong or useless | deny |
| `clippy::suspicious` | Code that is most likely wrong or useless | warn |
| `clippy::style` | Code that can be written more idiomatically | warn |
| `clippy::complexity` | Code that does something simple in a complex way | warn |
| `clippy::perf` | Code that can be written to run faster | warn |

A default group is on because its reports are useful for ordinary packages. `clippy::correctness` is deny-by-default: a hit fails `cargo clippy`. The other default groups warn. A warning still describes code that usually needs a decision. The progressive example in this subchapter uses `clippy::approx_constant`, a default lint that rejects an approximate constant such as `3.1415` when the standard library already provides `std::f64::consts::PI`.

Allow-by-default groups exist for stricter or more specialized checks:

| Group | What it contains | Default level |
|---|---|---|
| `clippy::pedantic` | Stricter lints that can produce false positives | allow |
| `clippy::restriction` | Lints that forbid selected language or library features | allow |
| `clippy::nursery` | New lints still under development | allow |
| `clippy::cargo` | Lints for `Cargo.toml` | allow |

Allow-by-default means Clippy stays silent unless the learner enables the group or a named lint. `clippy::pedantic` can report useful style while also producing false positives, so a project enables it when it has a documented reason. `clippy::nursery` holds lints whose reports can still change. `clippy::cargo` inspects the package manifest.

`clippy::restriction` is enabled one lint at a time. The whole group can reject ordinary, reasonable code and can contradict other Clippy lints. Enabling the entire group therefore turns Clippy into a set of bans that an ordinary package was not written to satisfy.

Lint levels can be changed on the command line or in source:

```console
cargo clippy -- -W clippy::pedantic
```

```rust
#![allow(clippy::style)]
```

`-W` sets the named lint or group to warn. `#![allow(clippy::style)]` is a crate-level attribute that silences that group in the current crate. A correctness lint is fixed, because the code is wrong or useless. A style lint can be allowed locally when the project has a documented reason. CI often treats remaining warnings as errors, so a local warning left in the tree later fails the automated job.

`cargo clippy --fix` applies Clippy suggestions that are machine-applicable. A suggestion that needs a human decision stays on the terminal. If `cargo clippy` reports that the command is missing, the `clippy` component is added with `rustup component add clippy`.

### rust-analyzer

`rust-analyzer` is the language server for Rust. A language server is a program that an editor queries while the source is open. The Language Server Protocol is the shared editor-to-server interface. An editor that speaks that protocol uses rust-analyzer for go-to-definition, find-all-references, completions, refactorings, and inline diagnostics.

The editor needs a language server because a command-line compiler reports after the learner asks for a build. A server can update navigation and diagnostics as the file changes, using the same package Cargo builds. Completions and go-to-definition then work on the crate roots and modules from 00.04.

The server needs three things: a `rust-analyzer` binary, an editor with LSP support, and the standard-library source. Visual Studio Code’s rust-analyzer extension bundles the binary. Other editors use the binary from `rustup`:

```console
rustup component add rust-analyzer
rustup component add rust-src
```

`rust-src` supplies the standard-library source so the server can resolve names such as `Vec` or `println` to their definitions. A missing `rust-src` component leaves those standard-library lookups incomplete even when the project source still compiles.

`rust-analyzer` can format through rustfmt and can show diagnostics from `rustc` and Clippy. It reports the same package that Cargo builds. A missing `Cargo.toml`, a wrong crate root, or an undeclared module still fails the same way as a command-line build. Opening a stray `.rs` file that sits outside a Cargo package therefore gives the server too little package information for a complete analysis.

The editor is a client. The compiler remains the authority on whether the program is valid. A quiet editor after a successful `cargo check` is a convenience. `cargo build`, `cargo test`, and `cargo clippy` remain the package checks.

### rustfix

`rustfix` applies compiler suggestions that have a clear correction. A suggestion is machine-applicable when the compiler can name the exact replacement. The learner uses rustfix through Cargo, which keeps the rewrite tied to the current package.

The toolchain needs this fixer because rustc and Clippy often already know the mechanical edit. An unused `mut` is the usual first example: the compiler warns, and the suggested source is the same binding written without `mut`. Applying that suggestion by hand is possible. `cargo fix` applies every machine-applicable rustc suggestion in one pass.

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

The compiler warns that `x` does not need to be mutable. `cargo fix` rewrites that binding to `let x = 42;`. After the rewrite, `cargo build` no longer prints that unused-mut warning, and the printed value stays `42`.

By default, `cargo fix` expects a version-control working tree with no uncommitted changes, so the rewrite can be reviewed as a diff. A dirty tree fails that safety check. `--allow-dirty` runs the fixer when uncommitted edits are present. `--allow-no-vcs` runs it in a scratch package that has no version control. The progressive example in this subchapter uses `--allow-no-vcs` because the package was created with `cargo new --vcs none`.

`cargo fix --edition` prepares source for the next edition. The `edition` field in `Cargo.toml` is still updated by hand afterwards. Edition migration belongs with the edition rules from 00.02; this subchapter uses `cargo fix` as the tool that applies compiler suggestions.

### Local documentation

A default toolchain includes `rust-docs`, a local copy of the official documentation. Local documentation exists so a lookup can match the installed toolchain even when a network copy is newer or older. `rustup doc` opens that copy in a browser.

```console
rustup doc
rustup doc --book
rustup doc --std
rustup doc --cargo
rustup doc std::vec::Vec
```

`rustup doc` opens the documentation index. `--book` opens The Rust Programming Language. `--std` opens the standard library API. `--cargo` opens the Cargo Book. `rustup doc std::vec::Vec` and `rustup doc std::f64::consts::PI` open one item by path.

The local set includes The Rust Programming Language, the standard library API, the Cargo Book, the Clippy Book, and the other official books shipped with the toolchain. `--path` prints the filesystem location of that copy. If the `rust-docs` component is missing, `rustup component add rust-docs` installs it. A lookup against a missing component fails until that install succeeds.

Local documentation for the current package is a separate command:

```console
cargo doc --open
```

`cargo doc` writes HTML under `target/doc` for the package and its dependencies, using the versions recorded for that build. `--open` builds that HTML and opens it in a browser. The pages therefore describe the crates this package actually compiled. rustdoc, documentation comments, and doctests are covered in 00.07. The tool fact that matters now is that both the toolchain docs and the package docs can be opened without leaving the machine.

`rustc --explain E0004` prints the extended explanation for a compiler error code. Error codes and diagnostic reading are taught in 00.06. The development-tools fact is that the installed compiler can explain its own codes locally.

### Debugger orientation

A debugger is a program that starts another program under inspection: it can pause at a source line, print local values, and show the call stack. A debug build contains the information a debugger needs to map machine code back to source lines and local variables. Cargo’s default `dev` profile produces that kind of build under `target/debug/`. Debug and release profiles are covered in 00.06.

Daily development still starts with the compiler, tests, rustfmt, and Clippy. The debugger is the tool for inspecting a running or crashed program when those checks leave a runtime question. A missing debug information mapping makes source lines and locals hard to recover, which is why orientation starts from a debug binary.

Rust toolchains ship wrappers that start a system debugger with Rust pretty-printers loaded:

- `rust-lldb` wraps LLDB
- `rust-gdb` wraps GDB

The wrappers start an already installed GDB or LLDB. Those debuggers come from the operating system or from a separate package. Starting a wrapper when the system debugger is absent fails until that debugger is installed. On Windows, `rust-lldb` is the usual wrapper. An editor debugger uses the same debug binary and the same debug information.

A first debugging session has a small shape:

1. Build the package with `cargo build`
2. Start the wrapper on the debug binary, for example `rust-lldb target/debug/hello_world`
3. Set a breakpoint, run the program, inspect the stack and local values

On Windows the binary name includes `.exe`, as covered with compilation in 00.06. This subchapter is orientation. Daily development still starts with the compiler, tests, rustfmt, and Clippy.

## Syntax and semantics

These tools operate on a Cargo package. They read the same manifest, crate roots, and source files as `cargo build`. The package is the unit each command shares. A missing manifest, a wrong crate root, or an undeclared module fails Cargo first, and the tools then have no complete package to inspect.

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

`cargo fmt` needs parseable source. If a file contains a syntax error, rustfmt reports that it cannot parse the file, and `cargo fmt --check` fails. `cargo clippy` and `cargo fix` need code that `cargo check` can analyze. A package that does not compile is fixed first; the linter and fixer then have a program to inspect. Running Clippy on a crate that still has a type error or an unknown name repeats the compiler diagnostics and withholds a useful lint report.

Clippy and rustfmt are toolchain components. If `cargo clippy` reports that the command is missing, the `clippy` component is added with `rustup component add clippy`. The same pattern applies to `rustfmt`. The command then succeeds on a crate the compiler accepts.

A successful local-tool pass looks like this: the tree is already formatted, Clippy reports no default lints, `cargo fix` finds no machine-applicable rewrite, local docs open, and `cargo build` writes a debug binary. A failed pass names the tool’s own check: unformatted source, a lint, a remaining compiler warning, a missing component, or a missing system debugger.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) formats a package with `cargo fmt` and checks the result with `cargo fmt --check`.
- [`02-progressive.md`](examples/02-progressive.md) runs Clippy, opens local documentation, and applies a compiler suggestion with `cargo fix`.
- [`03-engineering.md`](examples/03-engineering.md) uses rust-analyzer together with format, lint, local docs, and a debug build ready for a debugger.

Read the theory first, then run each example. Change one line, rerun the tool, and observe whether the tool rewrites the source, reports a lint, or leaves the program unchanged.

## Common mistakes

- **Formatting by hand.** `cargo fmt` is the style authority. Manual wrapping drifts as soon as the next edit lands, and `cargo fmt --check` then fails until the formatter rewrites the file.
- **Treating Clippy as optional decoration.** Correctness lints deny the build. Suspicious and complexity lints usually point at code that should be rewritten.
- **Enabling `clippy::restriction` as a whole group.** Those lints are selected one at a time. The whole group can reject ordinary, reasonable code.
- **Expecting rust-analyzer to replace Cargo.** The editor reports and navigates. `cargo build`, `cargo test`, and `cargo clippy` remain the package checks.
- **Running `cargo fix` on unrelated uncommitted edits.** The command rewrites source. A clean working tree keeps the fix reviewable. `--allow-dirty` is the explicit opt-in when the tree is dirty.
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

`rs-runframe` uses the same local tools. This subchapter records rustfmt and Clippy in the project and tags `v0.5.0`. The recorded setup is `cargo fmt`, `cargo fmt --check`, and `cargo clippy` on the library and binary layout from 00.04. rust-analyzer, local documentation, and debugger wrappers stay available as the same local tools while those two checks become part of the repository.

## Summary

- `cargo fmt` applies the community style. `cargo fmt --check` verifies it and exits with a non-zero status when the tree still needs rewriting.
- Clippy lint groups range from deny-by-default correctness checks to allow-by-default restriction lints. Restriction lints are enabled one at a time.
- rust-analyzer gives the editor language-server features backed by the same package Cargo builds. The compiler remains the authority on validity.
- `cargo fix` applies machine-applicable compiler suggestions and expects a clean version-control tree unless `--allow-dirty` or `--allow-no-vcs` is given.
- `rustup doc` opens toolchain documentation. `cargo doc --open` opens package documentation under `target/doc`.
- `rust-lldb` and `rust-gdb` start a system debugger on a debug build. The system debugger itself is installed separately.
