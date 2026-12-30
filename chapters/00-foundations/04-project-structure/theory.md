# Project structure

## Introduction

Cargo finds a package’s source by convention. A manifest names the package. A small set of directories tells Cargo which files are libraries, binaries, examples, and tests. Those conventions are the reason an unfamiliar Rust repository can be opened, built, and tested with the same commands as any other Cargo package.

This subchapter covers source layout, binaries, libraries, examples, tests, a modules overview, and a workspaces overview. Chapter 00.03 introduced packages, crates, and the manifest. Module files, visibility, and paths are taught in Chapter 01.11 and Chapter 01.12. Workspace dependency inheritance and features are taught in Chapter 09.09.

Chapter 00.03 built a package. This subchapter explains the shape of that package once it contains more than one source file.

## Core theory

### Conventional package layout

A Cargo package keeps its manifest, lock file, and source in a predictable place:

```text
hello_world/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── lib.rs
│   ├── main.rs
│   └── bin/
│       └── named-executable.rs
├── examples/
│   └── simple.rs
└── tests/
    └── integration.rs
```

`Cargo.toml` and `Cargo.lock` live at the package root. Source lives under `src/`. The default library crate root is `src/lib.rs`. The default binary crate root is `src/main.rs`. Additional binaries live in `src/bin/`. Examples live in `examples/`. Integration tests live in `tests/`.

Cargo auto-discovers these targets from the directory layout. A small package rarely needs `[[bin]]`, `[[example]]`, or `[[test]]` tables. Specialized paths can still be declared in the manifest; ordinary packages follow the layout above.

`target/` is generated output from 00.03. It is not part of the source layout.

### Binaries

A binary crate is an executable. It has a `main` function. `cargo new hello_world` creates a package with one binary crate rooted at `src/main.rs`. The binary name defaults to the package name.

Additional executables can be added without a second package:

- `src/bin/tool.rs` produces a binary named `tool`
- `src/bin/tool/main.rs` produces a multi-file binary named `tool`

`cargo run` runs the default binary. `cargo run --bin tool` runs a named binary.

A binary can use the public API of the same package’s library, and it can use the package’s `[dependencies]`.

### Libraries

A library crate defines functionality that other crates use. It has no `main` function. `cargo new --lib` creates a package with `src/lib.rs`.

A package may contain at most one library crate. The library crate name defaults to the package name, with hyphens replaced by underscores. A package named `hello-world` therefore produces a library crate named `hello_world`. Source code refers to that crate with the underscore form.

A library is useful when the same logic must be called from a binary, an example, a test, or another package. Consumers of a published crate depend on the library crate, as covered in 00.03.

### Library and binary in one package

A package can contain both `src/lib.rs` and `src/main.rs`. That layout produces two crates that share the package name: a library and a binary.

The usual split keeps `main` small. The binary reads arguments, calls the library, and reports the result. The library holds the behavior that tests, examples, and other crates can use.

```rust
// src/lib.rs
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
```

```rust
// src/main.rs
fn main() {
    println!("{}", hello_world::greet("world"));
}
```

Integration tests can call the library. They cannot `use` a binary’s private functions. A package that keeps important logic in `src/main.rs` alone is harder to test from `tests/`.

### Examples

Files in `examples/` demonstrate how to use the package. Each example is its own crate. An example can use the package library and both `[dependencies]` and `[dev-dependencies]`.

`cargo run --example simple` runs `examples/simple.rs`. `cargo test` compiles examples by default, so a broken example fails the ordinary test command even when the example itself contains no `#[test]` functions.

Examples are source. They are not build artifacts.

### Tests

Cargo looks for tests in two places.

Unit tests live next to the code they exercise, usually in a `#[cfg(test)]` module inside a source file under `src/`. They can call private items of that crate. `#[cfg(test)]` keeps that code out of a normal `cargo build`.

Integration tests live in `tests/`. Each file is a separate crate. An integration test uses the package library through its public API, the same way another crate would.

```rust
// tests/integration.rs
use hello_world::greet;

#[test]
fn greets() {
    assert_eq!(greet("world"), "Hello, world!");
}
```

Shared helpers for several integration tests belong in a directory such as `tests/common/mod.rs`. A file such as `tests/common.rs` is treated as its own integration-test crate and appears in `cargo test` output even when it contains no tests.

`cargo test` runs unit tests, integration tests, and documentation tests. Documentation tests are introduced here as a third group that `cargo test` executes; rustdoc and doctests are covered in 00.07. Writing tests as a discipline belongs later in the curriculum. This subchapter is concerned with where those files live.

### Modules overview

A crate is a tree of modules. Compilation starts at the crate root: `src/lib.rs` or `src/main.rs`. Additional source files become part of the crate only when a `mod` declaration includes them.

```text
src/
├── lib.rs
├── greet.rs
└── greet/
    └── name.rs
```

`mod greet;` in `src/lib.rs` loads `src/greet.rs` or `src/greet/mod.rs`. A submodule declared as `mod name;` inside `greet` loads `src/greet/name.rs` or `src/greet/name/mod.rs`.

Items are private to their parent module by default. `pub` makes an item visible to code that is allowed to reach that module. `use` brings a path into local scope.

A file that sits under `src/` is not automatically part of the crate. Cargo compiles the crate from the crate root, and the crate root must declare the modules it uses. Paths, visibility, and `pub use` are taught in Chapter 01.11 and Chapter 01.12. The layout fact that matters now is that modules organize one crate; they do not create additional packages.

### Workspaces overview

A workspace is a set of packages managed together. Members share one `Cargo.lock` at the workspace root and one output directory, usually `target/` at that same root.

Two common shapes exist:

- A root package: the root `Cargo.toml` contains both `[package]` and `[workspace]`
- A virtual workspace: the root `Cargo.toml` contains `[workspace]` and no `[package]`; member packages live in subdirectories

```toml
[workspace]
members = ["adder", "add_one"]
resolver = "3"
```

```toml
[dependencies]
add_one = { path = "../add_one" }
```

Membership does not create a dependency. One member depends on another only when its own `Cargo.toml` declares that dependency, typically as a path dependency.

`cargo build` in a member directory builds that package. From a virtual workspace root, the default is to build every member. `-p` selects one package. `--workspace` selects every member.

A workspace is useful when several related packages evolve together and should resolve dependencies once. A single package is enough until that split is justified. Workspace metadata, dependency inheritance, and feature unification are taught in Chapter 09.09. This subchapter covers the structural idea: several packages, one lock file, one target directory.

## Syntax and semantics

Cargo compiles targets. A target is a library, binary, example, test, or benchmark inferred from the package layout. The compiler still receives one crate root at a time. Cargo’s job is to choose those crate roots, pass the right dependencies, and place the artifacts under `target/`.

Auto-discovery follows these defaults:

1. `src/lib.rs` is the library, if the file exists
2. `src/main.rs` is the default binary, if the file exists
3. Each `src/bin/*.rs` or `src/bin/*/main.rs` is an extra binary
4. Each `examples/*.rs` or `examples/*/main.rs` is an example
5. Each `tests/*.rs` is an integration test

A package must contain at least one crate. A package may contain one library, any number of binaries, examples, and tests.

Useful commands for this layout:

```console
cargo new hello_world
cargo new --lib hello_lib
cargo build
cargo run
cargo run --bin named-executable
cargo run --example simple
cargo test
```

In a workspace, `cargo test --workspace` runs the tests of every member. `cargo test -p add_one` runs the tests of one member.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) inspects a binary package layout produced by `cargo new`.
- [`02-progressive.md`](examples/02-progressive.md) adds a library, an extra module file, an example, and an integration test.
- [`03-engineering.md`](examples/03-engineering.md) builds a small workspace with two members, a shared lock file, and a path dependency.

Read the theory first, then run each example. Move one source file, rebuild, and observe whether Cargo still finds the crate.

## Common mistakes

- **Putting package source beside the manifest.** Cargo looks for crate roots under `src/`, `examples/`, and `tests/`. A stray `main.rs` at the package root is not the default binary.
- **Creating a second library in one package.** A package has at most one library crate. A second library needs a second package, usually as a workspace member.
- **Leaving a source file undeclared.** `src/greet.rs` is part of the crate only after `mod greet;` appears in the crate root or in a parent module.
- **Testing a binary through `tests/`.** Integration tests import the library. Logic that must be tested from `tests/` belongs in `src/lib.rs`.
- **Sharing integration-test helpers as `tests/common.rs`.** That file becomes its own test crate. Helpers belong in `tests/common/mod.rs`.
- **Expecting a workspace member to see another member automatically.** A path dependency still has to be declared in the member manifest.
- **Creating a workspace for a package that still fits in one crate.** Layout conventions already organize libraries, binaries, modules, examples, and tests inside a single package.

## Engineering applications

A maintainable Rust repository uses the same layout everywhere:

- Clone a package and find the library, binary, examples, and tests without a custom build script.
- Keep command-line entry points small and put reusable behavior in a library.
- Run `cargo test` as the check that unit tests, integration tests, examples, and doctests still compile and pass.
- Split into workspace members when packages need separate manifests, versions, or dependency sets.
- Share one lock file across a workspace so every member builds against the same resolved versions.

`rs-runframe` starts as a small runnable workspace. Later project work uses these layout rules: source in conventional directories, a library for reusable behavior, binaries as entry points, tests beside the public API, and additional crates only when a split is justified.

## Summary

- Cargo discovers libraries, binaries, examples, and tests from a conventional directory layout.
- A package has at most one library crate and may have several binary crates.
- A library plus a small binary is the usual structure for a testable command-line package.
- Modules organize one crate. Workspaces organize several packages that share a lock file and a target directory.
- The same `cargo build`, `cargo run`, and `cargo test` commands work because the layout is conventional.
