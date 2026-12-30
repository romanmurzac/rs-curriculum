# Cargo

## Introduction

Cargo is the Rust package manager and build tool. `rustc` compiles one crate. Cargo describes a package, fetches its dependencies, invokes the compiler with the right arguments, and repeats that process the same way for every Cargo project.

This subchapter covers Cargo versus `rustc`, packages, crates, dependencies, `Cargo.toml`, `Cargo.lock`, and crates.io as a consumer. Project layout, workspaces, and the daily command loop come in later Chapter 00 subchapters. Publishing a crate is introduced here and taught fully in Chapter 09.16.

Chapter 00.02 installed the toolchain. Cargo is the tool that turns that toolchain into a repeatable project workflow.

## Core theory

### Cargo versus `rustc`

`rustc` is the compiler. A command such as `rustc hello.rs` compiles one source file into a binary. That works for a single file with no dependencies. It becomes brittle as soon as a program has several files, compiler flags, or external libraries.

Cargo sits above the compiler. It reads the package manifest, resolves dependencies, and invokes `rustc`. The usual commands are:

- `cargo build` compiles the package
- `cargo run` compiles and runs a binary
- `cargo check` checks that the package compiles without producing a final executable

The compiler still decides whether the program is valid. Cargo decides how that compiler is invoked.

### Packages and crates

A **package** is a set of source files plus a `Cargo.toml` manifest. The package has a name and a version. Those two fields identify it when another package depends on it.

A **crate** is a library or an executable. A package contains one or more crates. A small program is often one package with one binary crate. A library package produces a library crate that other packages can depend on.

The Cargo glossary also uses *project* as another name for a package. In this curriculum, *project* means `rs-runframe`. Inside Cargo documentation, the same word can mean a package.

`cargo new hello_world` creates a package directory with `Cargo.toml` and `src/main.rs`. `cargo new --lib` creates a library package. `cargo init` adds a manifest to an existing directory.

### `Cargo.toml`

`Cargo.toml` is the package manifest. Cargo generates a minimal one:

```toml
[package]
name = "hello_world"
version = "0.1.0"
edition = "2024"

[dependencies]
```

`[package]` holds package metadata. `name`, `version`, and `edition` are enough to build. `rust-version` can declare the minimum supported compiler, as covered in 00.02.

`[dependencies]` lists the libraries this package uses. An empty table means the package currently depends only on the standard library.

The file name is exactly `Cargo.toml`. Cargo does not accept `cargo.toml` or another spelling.

### Dependencies

A dependency is another package whose crate this package uses. The default source is crates.io.

```toml
[dependencies]
rand = "0.10.1"
```

`cargo add rand` writes that entry. Cargo then downloads `rand` and every package `rand` itself needs. Those extra packages are transitive dependencies.

The version string is a requirement, not a single frozen version. The default requirement is a caret requirement: `"0.10.1"` means `>=0.10.1, <0.11.0`. `"1.2.3"` means `>=1.2.3, <2.0.0`. Cargo may select a newer compatible version. It does not select a new incompatible major or minor version unless the requirement allows it.

Other dependency sources exist, including a local path and a Git repository. This subchapter uses crates.io, the default registry.

In source code, a library crate is brought into scope with `use`. The details of `use` belong to Chapter 01. The Cargo fact that matters now is that a dependency must be declared in `Cargo.toml` before the compiler can find that crate.

### crates.io as a consumer

crates.io is the public Rust package registry. Cargo uses it by default. Consuming a crate means finding it, adding it as a dependency, and building against the versions Cargo resolves.

A consumer reads the crate page for the name, current version, and documentation link. docs.rs publishes the documentation for published versions. This subchapter uses crates.io to obtain libraries.

`cargo search` can query the registry from the command line. The crate page remains the usual place to confirm the name and version before adding a dependency.

### Publishing a crate

crates.io is also where a library author publishes a crate for others to consume. Publishing uploads a packaged version of a library so Cargo can download it by name and version requirement. After publication, docs.rs builds the crate documentation.

A published version is immutable. A later change needs a new version. `cargo package` shows what would be uploaded. `cargo publish` uploads it. The package manifest needs publishing metadata such as a description and license.

This subchapter uses crates.io as a consumer: find a crate, add it, and build. The publishing workflow, including accounts, tokens, versioning, and yanking, is taught in Chapter 09.16.

### `Cargo.lock`

`Cargo.toml` describes dependency requirements. `Cargo.lock` records the exact versions Cargo selected, including transitive dependencies.

Cargo writes `Cargo.lock` on the first successful build and updates it when the resolved graph changes. The lock file is maintained by Cargo. It is not edited by hand.

The lock file makes a later build use the same dependency versions. `cargo update` ignores the current lock file, selects newer versions that still satisfy `Cargo.toml`, and writes a new lock file.

When in doubt, commit `Cargo.lock`. That is the default for a new package. An application such as `rs-runframe` keeps the lock file so every machine and CI job builds the same dependency graph. The lock file affects the local build. Consumers of a published library still follow `Cargo.toml` requirements.

### Build output

Cargo writes build artifacts under `target/`. A debug build of `hello_world` produces `target/debug/hello_world`, or `target\debug\hello_world.exe` on Windows. `cargo build --release` writes to `target/release`. Debug and release profiles are covered in 00.06.

`target/` is generated output. It is not source.

## Syntax and semantics

A Cargo build has three inputs that matter here:

1. `Cargo.toml`, written by the author
2. `Cargo.lock`, written by Cargo
3. The package source, starting at `src/main.rs` for a binary

Cargo resolves the dependency graph from the manifest and the lock file, fetches missing crates, then compiles dependencies before the local package. If a dependency is missing from the manifest, the compiler cannot resolve `use` of that crate. If a version requirement cannot be satisfied, Cargo fails before a usable binary is produced.

Useful commands:

```console
cargo new hello_world
cargo add rand
cargo build
cargo run
cargo check
cargo update
```

`cargo build` in an existing checkout is enough to fetch locked dependencies and compile. That is the same command used to build an unfamiliar Cargo package after cloning it.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) creates a package with `cargo new` and runs it with Cargo.
- [`02-progressive.md`](examples/02-progressive.md) adds a crates.io dependency and observes `Cargo.toml` and `Cargo.lock`.
- [`03-engineering.md`](examples/03-engineering.md) rebuilds from the lock file and then updates a dependency on purpose.

Read the theory first, then run each example. Change one dependency line, rebuild, and observe whether Cargo updates the lock file.

## Common mistakes

- **Invoking `rustc` by hand for a Cargo package.** Cargo already knows the crate root, edition, and dependencies. A manual `rustc` command skips that contract.
- **Confusing package and crate.** The package is the unit Cargo versions and depends on. The crate is the library or binary that package builds.
- **Editing `Cargo.lock` by hand.** Cargo owns that file. Change `Cargo.toml` or run `cargo update`.
- **Treating a version requirement as one exact version.** `"0.10.1"` allows compatible updates. The lock file records the exact version in use.
- **Forgetting transitive dependencies.** Adding one crate can download and compile several others.
- **Using crates.io only as a publishing site.** Most daily work is consuming crates. Publishing is a separate workflow, taught in Chapter 09.16.
- **Committing `target/`.** Build output is regenerated. The manifest, lock file, and source are the project.

## Engineering applications

Cargo is the normal interface to a Rust codebase:

- A repository is cloned and built with `cargo build`.
- Dependencies are declared once and fetched by Cargo, including transitive crates.
- `Cargo.lock` keeps CI and local machines on the same dependency versions.
- A library is consumed from crates.io by name and version requirement.
- Release builds use the same package with a different profile.

`rs-runframe` is a Cargo package. Later project work creates that package, records its manifest, and builds it with Cargo rather than with a handwritten `rustc` command.

## Summary

- `rustc` compiles a crate. Cargo builds packages and manages dependencies.
- A package is source plus `Cargo.toml`. A crate is a library or binary produced by that package.
- crates.io is the default registry for consuming dependencies.
- Publishing uploads a library crate for others to consume. That workflow is taught in Chapter 09.16.
- `Cargo.toml` states version requirements. `Cargo.lock` records the exact resolved versions.
- The same Cargo commands build every conventional Rust package.
