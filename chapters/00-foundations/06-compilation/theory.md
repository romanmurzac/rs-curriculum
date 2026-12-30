# Compilation

## Introduction

Rust is an ahead-of-time compiled language. `rustc` takes a crate’s source, checks that the program is valid, and produces native machine code. Cargo invokes that compiler for each crate in the package, including dependencies, and places the results under `target/`. The compiler is the gatekeeper described in 00.01: a program that violates the language rules does not become a runnable binary.

This subchapter covers a compilation pipeline overview, compiler diagnostics, and debug versus release profiles. Chapter 00.03 introduced Cargo versus `rustc` and the `target/` directory. Chapter 00.04 described crate roots and modules. Chapter 00.05 introduced local tools that sit beside the compiler. Chapter 00.08 turns check, build, and run into a daily loop. Chapter 10.01 covers compiler internals: later compilation stages, MIR, and LLVM.

Chapter 00.05 treated a debug build as the artifact a debugger loads. This subchapter explains what that build is, how it differs from a release build, and how to read the compiler’s reports while the program is being compiled.

## Core theory

### Ahead-of-time compilation

A Rust source file is compiled before it is run. `rustc main.rs` produces an executable next to the source for a single-file program. Cargo produces the same kind of native binary under `target/`. The finished executable can be copied to another machine and run there without installing Rust.

That model differs from interpreted languages, where the source is executed by a language runtime that must be present on the machine that runs the program. Rust compilation is a separate step: first the compiler accepts or rejects the crate, then the operating system runs the resulting binary.

Windows binaries use the `.exe` suffix. A `rustc` compile on Windows also writes a `.pdb` file with debug information. Cargo’s default debug build keeps that information under `target/debug/`.

### The crate as the compilation unit

`rustc` compiles one crate at a time. The input is the crate root: `src/main.rs` for a binary, `src/lib.rs` for a library. Additional source files become part of the crate through `mod` declarations, as covered in 00.04. The compiler follows those declarations. Cargo does not pass every `.rs` file on the command line.

```console
cargo build --verbose
```

`--verbose` prints each `rustc` invocation. Dependencies are compiled first. The local package is compiled against those already-built crates. A missing dependency, a wrong crate root, or an undeclared module fails that crate’s compilation.

A library crate produces a library artifact. A binary crate produces an executable. Linking is the last step for an executable: the compiler combines the crate’s machine code with the libraries it needs, including the standard library, and writes the binary. On Windows that link step needs the system linker from 00.02.

### A pipeline overview

From the learner’s point of view, compilation has a small set of stages:

1. Read the crate root and the modules it declares.
2. Parse the source and expand macros such as `println!`.
3. Resolve names, infer types, and check the language rules, including ownership and borrowing.
4. Generate machine code.
5. Link an executable when the crate is a binary.

Stage 3 is where most diagnostics appear. A type error, an unknown name, or a borrow error stops the crate before a usable binary is produced. Stage 5 can still fail after the language checks succeed, for example when the linker is missing.

`cargo check` analyzes the crate without the final code-generation step. It is faster than `cargo build` and is the usual command while writing code. Some diagnostics appear only during code generation, so a successful `cargo check` is followed by `cargo build` when an executable or a complete compile is required.

Incremental compilation stores intermediate results under `target/`. A later rebuild of the same crate reuses that work when the relevant source has not changed. Cargo enables incremental compilation for the `dev` profile by default.

Chapter 10.01 names the compiler’s internal representations and backends. This subchapter uses the pipeline as a map of what Cargo and `rustc` do with a package.

### Compiler diagnostics

When `rustc` rejects a crate, it prints a diagnostic. A typical error has a level, a code, a message, a source span, and often a `help` or `note` line:

```text
error[E0425]: cannot find value `count` in this scope
 --> src/main.rs:2:16
  |
2 |     println!("{count}");
  |                ^^^^^ not found in this scope
```

Errors fail the build. Cargo then reports that the crate could not be compiled. Warnings report suspicious or unused code and still allow a successful build by default.

Many diagnostics name an error code such as `E0425`. `rustc --explain E0425` prints the extended explanation for that code. The error-code index lists every code the compiler can emit.

A useful reading order is:

1. Read the first error’s message and the highlighted source span.
2. Apply the `help` line when it names a concrete correction.
3. Open `rustc --explain` when the code is unfamiliar.
4. Rebuild and look at the next remaining error.

Later errors can be consequences of the first one. Fixing the first diagnostic often clears several follow-on reports.

`cargo check` and `cargo build` both surface these diagnostics. rust-analyzer, covered in 00.05, shows the same compiler reports in the editor.

### Lints

Besides hard errors, `rustc` runs lints. A lint is a compiler check that can warn, deny, or stay silent, depending on its level.

```rust
fn main() {
    let count = 1;
}
```

That program compiles and warns that `count` is unused. The lint `unused_variables` is set to warn by default. A warning does not stop `cargo build`. The binary is produced, and the unused binding remains a signal that the source needs attention.

Lint levels that matter here:

| Level | Effect |
|---|---|
| `allow` | The lint is silent |
| `warn` | The compiler prints a warning |
| `deny` | The compiler treats the lint as an error |
| `forbid` | The lint is an error and cannot be lowered later in the same crate |

A lint can be changed with a compiler flag or with an attribute:

```console
cargo rustc -- -D unused_variables
```

```rust
#![deny(unused_variables)]
```

`cargo rustc --` passes extra flags to the final compiler invocation for the selected target. `RUSTFLAGS` passes flags to every `rustc` invocation Cargo starts.

Cargo compiles dependencies with warnings capped, so a dependency’s unused-code warning stays out of the local build output. The local package still sees its own warnings.

Clippy, covered in 00.05, adds further lints on top of these compiler lints. The compiler remains the authority on whether the crate is valid.

### Debug and release profiles

A Cargo profile is a named set of compiler settings. The settings control optimization, debug information, overflow checks, and related compile-time choices.

Cargo has four built-in profiles: `dev`, `release`, `test`, and `bench`. Ordinary `cargo build`, `cargo check`, and `cargo run` use `dev`. `cargo build --release` uses `release`. `cargo test` uses `test`, which inherits `dev`. `cargo bench` uses `bench`, which inherits `release`.

The two profiles used for ordinary binaries differ in purpose:

| Setting | `dev` | `release` |
|---|---|---|
| `opt-level` | `0` | `3` |
| `debug` | full debug information | no debug information |
| `debug-assertions` | enabled | disabled |
| `overflow-checks` | enabled | disabled |
| `incremental` | enabled | disabled |
| `codegen-units` | `256` | `16` |

`dev` favors fast rebuilds and a binary that a debugger can inspect. Cargo reports that build as unoptimized with debuginfo and writes it under `target/debug/`. `release` favors runtime speed. Cargo writes that build under `target/release/`. Optimizations make the release binary run faster and make compilation take longer.

Integer overflow shows the runtime difference. A `u8` holds values from 0 through 255. Adding 1 to 255 overflows. With the `dev` profile, overflow checks are enabled and the program panics at runtime. With the `release` profile, those checks are disabled and the value wraps: 255 plus 1 becomes 0. The Book treats relying on that wrapping as an error. Integer types and wrapping methods belong to Chapter 01. The profile fact that matters now is that the same source can panic in a debug build and wrap in a release build.

`debug-assertions` enables `debug_assert!` and `cfg(debug_assertions)`. Those checks run in development builds and are omitted from a default release build.

A debug build is the binary 00.05 loads in a debugger. A release build is the binary used to ship a program and to measure running time. Benchmarking a `dev` binary reports unoptimized speed.

### Customizing a profile

Profile settings can be changed in the workspace-root `Cargo.toml`:

```toml
[profile.release]
debug = true
```

Cargo reads `[profile]` tables from the workspace root. Profile tables in a dependency manifest are ignored.

A small set of settings covers ordinary work:

- `opt-level` selects the optimization level. `0` disables optimizations. `3` enables all optimizations. `"s"` and `"z"` prefer smaller binaries.
- `debug` selects how much debug information is included.
- `overflow-checks` and `debug-assertions` select the extra runtime checks described above.
- `lto` enables link-time optimization across crates, at the cost of a longer link.
- `panic = "abort"` ends the process on panic instead of unwinding.

`cargo build --profile name` builds with a named profile. A user-defined profile is stored under `target/<name>/`. The `dev` and `test` profiles share the `debug` directory. The `release` and `bench` profiles share the `release` directory.

Default `dev` and `release` settings are enough until a project has a documented reason to change them.

## Syntax and semantics

A Cargo compilation has these inputs:

1. The package source, starting at each crate root
2. `Cargo.toml`, including any `[profile]` tables at the workspace root
3. The selected profile, `dev` by default or `release` with `--release`
4. The installed toolchain and linker

Cargo compiles dependencies, then each selected local crate. `rustc` receives the crate root, the edition, the profile flags, and the paths of already-built dependencies. A language error fails that crate. A successful binary build writes the executable under the profile’s output directory.

Useful commands:

```console
cargo check
cargo build
cargo build --release
cargo build --verbose
cargo run
cargo run --release
rustc --explain E0425
```

`cargo run` builds with the `dev` profile and runs the debug binary. `cargo run --release` builds and runs the release binary.

`cargo check` is the fast validity check. `cargo build` produces artifacts. `cargo build --release` produces the optimized artifacts.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) builds a package with the default `dev` profile and inspects the debug binary.
- [`02-progressive.md`](examples/02-progressive.md) triggers a compiler error, reads the diagnostic, and opens `rustc --explain`.
- [`03-engineering.md`](examples/03-engineering.md) compares debug and release builds, including integer overflow behavior.

Read the theory first, then run each example. Change one line, rebuild, and observe whether the compiler reports an error, a warning, or a successful binary.

## Common mistakes

- **Running source without compiling it.** Rust produces a native binary first. `cargo run` compiles, then executes that binary.
- **Using `cargo check` as the last compile before shipping.** Check skips final code generation. A release artifact still needs `cargo build --release`.
- **Skipping past the first diagnostic.** Later errors often follow from the first one. The first span and its `help` line are the starting point.
- **Treating warnings as noise.** Unused bindings and similar lints compile, and they still describe code that needs a decision.
- **Shipping or benchmarking a `dev` binary.** The default build is unoptimized. Release work uses `--release` and `target/release/`.
- **Expecting a release overflow to panic.** Default release builds wrap on integer overflow. Overflow checks belong to the `dev` profile unless a profile enables them.
- **Putting `[profile]` settings in a dependency manifest.** Cargo reads profiles from the workspace root.
- **Confusing rustup install profiles with Cargo build profiles.** 00.02’s `minimal` and `default` profiles choose toolchain components. This subchapter’s `dev` and `release` profiles choose compiler settings.

## Engineering applications

A local Rust workflow compiles with a clear split between iteration and delivery:

- `cargo check` is the frequent validity check while editing.
- `cargo build` produces the debug binary used to run and to debug.
- Compiler diagnostics and `rustc --explain` are the first response to a failed build.
- Warnings are cleaned up or denied by a documented project rule.
- `cargo build --release` produces the binary that is measured, packaged, or given to a user.
- Profile overrides live in the workspace-root manifest when the defaults are not enough.

`rs-runframe` uses the same compilation model. Later project work checks, builds, and runs that package with these commands and profiles.

## Summary

- `rustc` compiles one crate from its crate root. Cargo invokes the compiler for the package and its dependencies.
- The pipeline parses the crate, checks the language rules, generates machine code, and links a binary.
- Diagnostics name a level, often an error code, and a source span. `rustc --explain` opens the extended text for that code.
- The `dev` profile produces a fast, unoptimized debug build under `target/debug/`.
- The `release` profile produces an optimized build under `target/release/`, with different overflow and debug-assertion defaults.
- `cargo check` validates quickly. `cargo build` and `cargo build --release` produce the artifacts those checks describe.
