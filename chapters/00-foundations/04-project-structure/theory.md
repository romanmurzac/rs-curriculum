# Project structure

## Introduction

Cargo finds a package’s source by convention. A convention is a default rule Cargo follows when the manifest does not declare a custom path. A manifest names the package. A small set of directories tells Cargo which files are libraries, binaries, examples, and tests. Those conventions are the reason an unfamiliar Rust repository can be opened, built, and tested with the same commands as any other Cargo package.

This subchapter covers source layout, binaries, libraries, examples, tests, a modules overview, and a workspaces overview. Chapter 00.03 introduced packages, crates, and the manifest. Module files, visibility, and paths are taught in Chapter 01.11 and Chapter 01.12. Workspace dependency inheritance and features are taught in Chapter 09.09.

Chapter 00.03 built a package. This subchapter explains the shape of that package once it contains more than one source file.

## Core theory

### Conventional package layout

A package layout is the placement of the manifest, lock file, and source files that Cargo expects. Cargo needs this layout so it can find crate roots without a custom build script. A crate root is the source file where compilation of one crate starts. A Cargo package keeps its manifest, lock file, and source in a predictable place:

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

`Cargo.toml` and `Cargo.lock` live at the package root. The package root is the directory that contains the manifest. Source lives under `src/`. The default library crate root is `src/lib.rs`. The default binary crate root is `src/main.rs`. Additional binaries live in `src/bin/`. Examples live in `examples/`. Integration tests live in `tests/`. Each of those target kinds is explained in a later section. The fact that matters here is the directory that holds each kind.

Cargo auto-discovers these targets from the directory layout. Auto-discovery means Cargo lists the crates to compile by looking at conventional file names. A small package rarely needs `[[bin]]`, `[[example]]`, or `[[test]]` tables. Those tables are manifest entries that name a target and, optionally, a custom path. Specialized paths can still be declared in the manifest; ordinary packages follow the layout above.

`target/` is generated output from 00.03. The source layout is the manifest, lock file, and the conventional source directories.

The learner who clones a conventional package runs `cargo build` or `cargo run` from the package root. Cargo reads `Cargo.toml`, looks for crate roots in the conventional directories, and compiles the crates it finds. When source is placed beside the manifest, for example as a stray `main.rs` at the package root, Cargo looks for the default binary at `src/main.rs`. A file at the package root sits outside that default path. When the expected crate root is missing, Cargo reports that the package has no target to build, or it builds only the targets that still exist.

### Binaries

A binary crate is an executable. An executable is a program the operating system can run. It has a `main` function. `main` is the entry point the operating system starts. Cargo needs a binary crate so a package can produce a program that `cargo run` starts. `cargo new hello_world` creates a package with one binary crate rooted at `src/main.rs`. The binary name defaults to the package name.

Additional executables can be added without a second package:

- `src/bin/tool.rs` produces a binary named `tool`
- `src/bin/tool/main.rs` produces a multi-file binary named `tool`

A multi-file binary uses a directory under `src/bin/` with its own `main.rs`. Other files of that binary still have to be declared as modules, which the modules section explains. The binary name is the file stem or the directory name, without a `.rs` suffix.

`cargo run` runs the default binary. `cargo run --bin tool` runs a named binary. The learner who added `src/bin/tool.rs` runs that second command and the `tool` binary starts. Cargo looks for `src/main.rs` as the default binary and for each conventional file under `src/bin/` as an extra binary. When `--bin` names a binary that does not exist, Cargo reports that the target is missing and no program starts. When `src/main.rs` is absent and only named binaries exist, `cargo run` needs `--bin` to choose one.

A binary can use the public API of the same package’s library, and it can use the package’s `[dependencies]`. A public API is the set of functions and types the library exposes for other crates to call. `[dependencies]` is the manifest table of external packages, as covered in 00.03.

### Libraries

A library crate defines functionality that other crates use. It has no `main` function. Cargo and other crates need a library so the same behavior can be called from a binary, an example, a test, or another package. `cargo new --lib` creates a package with `src/lib.rs`.

A package may contain at most one library crate. The one-library rule exists because a package has one crate name that dependents `use`. The library crate name defaults to the package name, with hyphens replaced by underscores. A package named `hello-world` therefore produces a library crate named `hello_world`. Source code refers to that crate with the underscore form. A hyphen is valid in a package name and invalid in a Rust crate identifier used in source.

A library is useful when the same logic must be called from a binary, an example, a test, or another package. Consumers of a published crate depend on the library crate, as covered in 00.03.

The learner who wants reusable behavior places that behavior in `src/lib.rs` or in modules declared from that crate root, then calls it from `src/main.rs`. The compiler starts library compilation at `src/lib.rs`. When a second `src/` file tries to be another library crate root inside the same package, Cargo still recognizes only one library. A second library needs a second package. When library source uses a hyphenated package name in a `use` path, the compiler cannot find that crate; the crate name uses underscores.

### Library and binary in one package

A package can contain both `src/lib.rs` and `src/main.rs`. That layout produces two crates that share the package name: a library and a binary. Sharing the package name means the binary, and other crates, refer to the library with the library crate name derived from the package name.

The usual split keeps `main` small. The binary reads arguments, calls the library, and reports the result. The library holds the behavior that tests, examples, and other crates can use. An integration test is a separate crate under `tests/` that calls the package library through its public API. The tests section explains that crate in full. This split exists so those tests can call the library.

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

`pub` makes `greet` visible outside the library crate. `&str` and `String` are text types taught in Chapter 01. `hello_world::greet` is a path to the library function. `format!` builds a `String`. The compiler compiles the library first, then compiles the binary and lets the binary call the public library items. When `greet` is missing `pub`, the binary cannot call it, the compiler reports that the function is private, and no binary is produced. When the important logic lives only in `src/main.rs`, integration tests cannot import that logic.

Integration tests can call the library. They cannot `use` a binary’s private functions. A package that keeps important logic in `src/main.rs` alone is harder to test from `tests/`.

### Examples

An example is a small program that demonstrates how to use the package. Files in `examples/` demonstrate how to use the package. Each example is its own crate. Being its own crate means Cargo compiles the example from that example file as a crate root, separate from the library and the default binary.

An example can use the package library and both `[dependencies]` and `[dev-dependencies]`. `[dev-dependencies]` is a manifest table of packages used while developing and testing, including examples and tests. The package library is available because Cargo compiles the example against that library.

`cargo run --example simple` runs `examples/simple.rs`. The learner adds `examples/simple.rs` and runs that command. Cargo compiles the example crate and starts it. When the example file is missing, Cargo reports that the example target does not exist. `cargo test` compiles examples by default, so a broken example fails the ordinary test command even when the example itself contains no `#[test]` functions. A `#[test]` function is a unit or integration test; that form is explained in the next section. Compiling examples during `cargo test` keeps demonstration programs from rotting.

Examples are source. Build artifacts live under `target/`.

### Tests

A test is a function or program that checks declared behavior. Cargo looks for tests in two places. Two places exist because some tests need access to private items of one crate, and some tests must use the package the way an external consumer would.

Unit tests live next to the code they exercise, usually in a `#[cfg(test)]` module inside a source file under `src/`. A unit test can call private items of that crate. `#[cfg(test)]` keeps that code out of a normal `cargo build`. `cfg` is a compile-time configuration flag. The `test` configuration is set when `cargo test` compiles the crate, and it is unset for an ordinary `cargo build`. The learner adds a test module next to library code and runs `cargo test`. The compiler includes the test module only for that test build. When a unit test calls a missing function, `cargo test` fails and reports the failing test. When the same test code is left outside `#[cfg(test)]`, an ordinary `cargo build` still compiles it as part of the crate.

Integration tests live in `tests/`. Each file is a separate crate. An integration test uses the package library through its public API, the same way another crate would.

```rust
// tests/integration.rs
use hello_world::greet;

#[test]
fn greets() {
    assert_eq!(greet("world"), "Hello, world!");
}
```

`#[test]` marks a test function. `assert_eq!` checks that two values are equal and fails the test when they differ. The learner runs `cargo test`. Cargo compiles each `tests/*.rs` file as its own crate, linked against the package library. When the test calls a private library item, the compiler reports that the item is private. When the package has no library crate, an integration test cannot `use` the package library.

Shared helpers for several integration tests belong in a directory such as `tests/common/mod.rs`. A helper is a function several tests call. A file such as `tests/common.rs` is treated as its own integration-test crate and appears in `cargo test` output even when it contains no tests. Cargo auto-discovers every `tests/*.rs` file as a test crate. A directory with `mod.rs` is the conventional way to share a module without creating an extra test crate.

`cargo test` runs unit tests, integration tests, and documentation tests. Documentation tests are introduced here as a third group that `cargo test` executes; rustdoc and doctests are covered in 00.07. A documentation test is a code block in crate documentation that rustdoc compiles and runs. Writing tests as a discipline belongs later in the curriculum. This subchapter is concerned with where those files live.

### Modules overview

A module is a named group of items inside a crate. A crate is a tree of modules. Compilation starts at the crate root: `src/lib.rs` or `src/main.rs`. Additional source files become part of the crate only when a `mod` declaration includes them. Modules exist so one crate can be split across files while remaining one compilation unit.

```text
src/
├── lib.rs
├── greet.rs
└── greet/
    └── name.rs
```

`mod greet;` in `src/lib.rs` loads `src/greet.rs` or `src/greet/mod.rs`. A submodule declared as `mod name;` inside `greet` loads `src/greet/name.rs` or `src/greet/name/mod.rs`. File lookup follows the module path. The compiler reads the crate root first, then reads each declared module file.

Items are private to their parent module by default. An item is a function, type, or other named declaration. `pub` makes an item visible to code that is allowed to reach that module. `use` brings a path into local scope. A path is a name such as `greet::message` that identifies an item through modules.

A file that sits under `src/` is part of the crate only after a `mod` declaration includes it. Cargo compiles the crate from the crate root, and the crate root must declare the modules it uses. The learner who adds `src/greet.rs` also writes `mod greet;` in `src/lib.rs`. The compiler then includes that file. When the file exists and the `mod` declaration is missing, the compiler does not read the file as part of the crate. Calls that expect items from that file then fail because those items are absent. When the `mod` declaration is present and the file is missing, the compiler reports that it cannot find the module file.

Paths, visibility, and `pub use` are taught in Chapter 01.11 and Chapter 01.12. The layout fact that matters now is that modules organize one crate; they do not create additional packages.

### Workspaces overview

A workspace is a set of packages managed together. Members share one `Cargo.lock` at the workspace root and one output directory, usually `target/` at that same root. A workspace exists so several related packages can resolve dependencies once and build into one artifact directory. A member is a package listed in the workspace.

Two common shapes exist:

- A root package: the root `Cargo.toml` contains both `[package]` and `[workspace]`
- A virtual workspace: the root `Cargo.toml` contains `[workspace]` and no `[package]`; member packages live in subdirectories

A root package is itself a package and also the workspace root. A virtual workspace is a workspace root whose `Cargo.toml` contains `[workspace]` and no `[package]`. Member packages live in subdirectories.

```toml
[workspace]
members = ["adder", "add_one"]
resolver = "3"
```

```toml
[dependencies]
add_one = { path = "../add_one" }
```

`members` lists the package directories. `resolver = "3"` selects the dependency resolver version used by current packages. A path dependency names another package by filesystem path. Membership does not create a dependency. One member depends on another only when its own `Cargo.toml` declares that dependency, typically as a path dependency.

`cargo build` in a member directory builds that package. From a virtual workspace root, the default is to build every member. `-p` selects one package. `--workspace` selects every member.

The learner who creates a two-member workspace runs `cargo build` from the workspace root and then inspects `Cargo.lock` and `target/`. Cargo writes one lock file and one target directory at the workspace root. When a member tries to `use` another member without a declared path dependency, the compiler cannot find that crate. When `cargo build` is run from a virtual workspace root, every member is built unless `-p` selects one.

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

The compiler still checks each crate root as a complete crate. A missing `mod` declaration, a private item called from another crate, or a missing crate root is reported by the compiler or by Cargo. The learner who moves a source file out of a conventional directory then reruns `cargo build` and observes whether Cargo still finds the crate.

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

`cargo new hello_world` creates a binary package. `cargo new --lib hello_lib` creates a library package. `cargo build` compiles the package targets. `cargo run` starts the default binary. `cargo run --bin named-executable` starts a named binary. `cargo run --example simple` starts an example. `cargo test` runs the tests and compiles examples.

In a workspace, `cargo test --workspace` runs the tests of every member. `cargo test -p add_one` runs the tests of one member.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) inspects a binary package layout produced by `cargo new`.
- [`02-progressive.md`](examples/02-progressive.md) adds a library, an extra module file, an example, and an integration test.
- [`03-engineering.md`](examples/03-engineering.md) builds a small workspace with two members, a shared lock file, and a path dependency.

Read the theory first, then run each example. Move one source file, rebuild, and observe whether Cargo still finds the crate.

## Common mistakes

- **Putting package source beside the manifest.** Cargo looks for crate roots under `src/`, `examples/`, and `tests/`. The default binary is `src/main.rs`. A stray `main.rs` at the package root sits outside that default. `cargo run` then fails to find the expected crate root, or it builds a different target.
- **Creating a second library in one package.** A package has at most one library crate. A second library needs a second package, usually as a workspace member.
- **Leaving a source file undeclared.** `src/greet.rs` is part of the crate only after `mod greet;` appears in the crate root or in a parent module. The compiler ignores an undeclared file.
- **Testing a binary through `tests/`.** Integration tests import the library. Logic that must be tested from `tests/` belongs in `src/lib.rs`.
- **Sharing integration-test helpers as `tests/common.rs`.** That file becomes its own test crate. Helpers belong in `tests/common/mod.rs`.
- **Expecting a workspace member to see another member automatically.** A path dependency still has to be declared in the member manifest. Membership alone leaves the other crate unknown to the compiler.
- **Creating a workspace for a package that still fits in one crate.** Layout conventions already organize libraries, binaries, modules, examples, and tests inside a single package.

## Engineering applications

A maintainable Rust repository uses the same layout everywhere:

- Clone a package and find the library, binary, examples, and tests without a custom build script.
- Keep command-line entry points small and put reusable behavior in a library.
- Run `cargo test` as the check that unit tests, integration tests, examples, and doctests still compile and pass.
- Split into workspace members when packages need separate manifests, versions, or dependency sets.
- Share one lock file across a workspace so every member builds against the same resolved versions.

`rs-runframe` follows those layout rules. Chapter 00.04 adds the library and binary layout to the runnable package from 00.03, keeps tests in the conventional places, and tags the repository `v0.4.0`. Source stays in conventional directories, reusable behavior lives in the library, the binary stays a small entry point, and additional crates wait until a split is justified.

## Summary

- Cargo discovers libraries, binaries, examples, and tests from a conventional directory layout.
- A package has at most one library crate and may have several binary crates.
- A library plus a small binary is the usual structure for a testable command-line package.
- Modules organize one crate. Workspaces organize several packages that share a lock file and a target directory.
- The same `cargo build`, `cargo run`, and `cargo test` commands work because the layout is conventional.
- Chapter 00.04 adds library and binary layout and tags `v0.4.0`.
