# Cargo

## Introduction

Cargo is the Rust package manager and build tool. A package manager is a program that describes a project, fetches the libraries that project uses, and builds it in a repeatable way. A build tool is a program that invokes the compiler with the right arguments and records the result. A package is a set of source files plus a `Cargo.toml` manifest. A crate is a library or an executable. `rustc` compiles one crate. Cargo describes a package, fetches its dependencies, invokes the compiler with the right arguments, and repeats that process the same way for every Cargo project.

This subchapter covers Cargo versus `rustc`, packages, crates, dependencies, `Cargo.toml`, `Cargo.lock`, and crates.io as a consumer. Project layout, workspaces, and the daily command loop come in later Chapter 00 subchapters. Publishing a crate is introduced here and taught fully in Chapter 09.16.

Chapter 00.02 installed the toolchain. Cargo is the tool that turns that toolchain into a repeatable project workflow.

## Core theory

### Cargo versus `rustc`

`rustc` is the compiler. A command such as `rustc hello.rs` compiles one source file into a binary. That works for a single file with no dependencies. A dependency is another package whose crate this package uses; dependencies are explained fully in a later section. Manual `rustc` invocation becomes brittle as soon as a program has several files, compiler flags, or external libraries. A compiler flag is an option passed to `rustc`, such as the edition or the output path. Brittle here means each extra file or library requires a longer hand-written command, and two machines can easily invoke the compiler differently.

Cargo sits above the compiler. Sitting above the compiler means Cargo reads project files, decides the compiler arguments, and then starts `rustc`. Cargo reads the package manifest, resolves dependencies, and invokes `rustc`. A manifest is the file that names the package and lists its dependencies. Resolving dependencies means choosing exact versions that satisfy the declared requirements and downloading any missing crates.

The usual commands are:

- `cargo build` compiles the package
- `cargo run` compiles and runs a binary
- `cargo check` checks that the package compiles without producing a final executable

The learner runs `cargo build` from the package directory. Cargo reads the manifest, fetches missing crates, and invokes `rustc` for each crate that must be compiled. The compiler still decides whether the program is valid. Cargo decides how that compiler is invoked. When the source is invalid, `rustc` reports a diagnostic and Cargo reports that the build failed. When Cargo cannot find the package, for example because the command was run outside a package directory, Cargo reports that it could not find `Cargo.toml` and no compiler invocation starts.

`cargo check` is the faster check while source is being written, because it stops before the final executable is produced. The language and the daily workflow need this command so a programmer can ask whether the crate is valid without waiting for a finished binary. `cargo run` is the command that both compiles and starts the binary. After a successful `cargo build`, the binary exists under `target/`, which is explained in the build-output section.

A small binary package uses this model as follows. The learner runs `cargo new hello_world`, enters the package directory, and runs `cargo run`. Cargo reads `Cargo.toml`, compiles `src/main.rs`, writes the binary under `target/debug/`, and starts that binary. Cargo checks that a package manifest exists and that the compiler accepts the crate. When the crate is invalid, Cargo prints the compiler diagnostic and starts no program. When the command is run in a directory with no manifest, Cargo reports that it could not find `Cargo.toml`.

### Packages and crates

A **package** is a set of source files plus a `Cargo.toml` manifest. The package has a name and a version. Those two fields identify it when another package depends on it. Identification by name and version is needed because Cargo downloads, versions, and depends on packages, and two packages must be distinguishable in a dependency graph. A dependency graph is the set of packages a build needs, including the packages those packages themselves need.

A **crate** is a library or an executable. A package contains one or more crates. A small program is often one package with one binary crate. A library package produces a library crate that other packages can depend on. The package is the unit Cargo versions and depends on. The crate is the compilation unit the compiler builds: one crate root becomes one library or one binary.

The Cargo glossary also uses *project* as another name for a package. In this curriculum, *project* means `rs-runframe`. Inside Cargo documentation, the same word can mean a package. The reader who sees “package” in Cargo commands is looking at the unit with `Cargo.toml`. The reader who sees “crate” is looking at the library or binary that package builds.

`cargo new hello_world` creates a package directory with `Cargo.toml` and `src/main.rs`. `src/main.rs` is the default binary crate root. A crate root is the source file where compilation of that crate starts. `cargo new --lib` creates a library package, with `src/lib.rs` as the library crate root. `cargo init` adds a manifest to an existing directory. The learner who already has a named repository uses `cargo init` to add a manifest to that existing directory, or `cargo new` to create a new package directory. Cargo writes the conventional files. When `Cargo.toml` is missing after that step, later Cargo commands cannot find the package.

A later `cargo build` asks Cargo to compile the crates that package contains. If the package has no crate root Cargo can find, the build fails because there is no crate to compile. Chapter 00.04 covers the full layout rules. The fact that matters now is that a package is source plus a manifest, and a crate is the library or binary that source produces.

### `Cargo.toml`

`Cargo.toml` is the package manifest. A manifest is the file Cargo reads to learn the package name, version, edition, and dependencies. Cargo generates a minimal one:

```toml
[package]
name = "hello_world"
version = "0.1.0"
edition = "2024"

[dependencies]
```

TOML is the configuration format Cargo uses. `[package]` holds package metadata. Metadata is information about the package, distinct from the source that implements it. `name`, `version`, and `edition` are enough to build. `name` identifies the package. `version` records the package version, written in the `MAJOR.MINOR.PATCH` form used by Cargo. `edition` selects the language rules, as covered in 00.02. `rust-version` can declare the minimum supported compiler, as covered in 00.02.

`[dependencies]` lists the libraries this package uses. An empty table means the package currently depends only on the standard library. The standard library ships with the toolchain and needs no crates.io entry.

The file name is exactly `Cargo.toml`. Cargo looks for that exact spelling. A file named `cargo.toml` or any other spelling is a different file name. The learner creates or lets Cargo generate this exact file at the package root, then runs `cargo build`. Cargo looks for `Cargo.toml`, reads `[package]`, and compiles the crate. When the file is missing or spelled differently, Cargo reports that it could not find the manifest. When `name`, `version`, or a required field is malformed, Cargo reports a manifest error and compiles no package.

`Cargo.toml` exists so every Cargo command can find the same package identity and dependency list. A programmer who edits only the source and never records a crates.io library in `[dependencies]` leaves the compiler unable to find that library. The manifest is the place Cargo checks first.

### Dependencies

A dependency is another package whose crate this package uses. Cargo needs a declared dependency because the compiler can find an external crate only after Cargo has resolved it and passed it to `rustc`. The default source is crates.io, the public registry explained in the next section.

```toml
[dependencies]
rand = "0.10.1"
```

`rand` is the package name. `"0.10.1"` is a version requirement. A version requirement is a range of versions the package is willing to use.

`cargo add rand` writes that entry. Cargo then downloads `rand` and every package `rand` itself needs. Those extra packages are transitive dependencies. A transitive dependency is a package required by a direct dependency, even when the local manifest does not name it. The learner adds one crate and then observes that `cargo build` may download several packages. Cargo resolves the whole graph. When a transitive package cannot be fetched, the build fails even though the local manifest names only the direct dependency.

The version string is a requirement. A requirement names a range of acceptable versions. The default requirement is a caret requirement: `"0.10.1"` means `>=0.10.1, <0.11.0`. `"1.2.3"` means `>=1.2.3, <2.0.0`. A caret requirement allows compatible updates inside the declared range. Cargo may select a newer compatible version. Cargo selects a new incompatible major or minor version only when the requirement allows it. A major version is the first number in `1.2.3`. A minor version is the second number. For versions that start with `0`, such as `0.10.1`, the caret range stops before the next minor version.

Other dependency sources exist, including a local path and a Git repository. This subchapter uses crates.io, the default registry. A path dependency names a package on disk. A Git dependency names a package in a Git repository.

In source code, a library crate is brought into scope with `use`. The details of `use` belong to Chapter 01. The Cargo fact that matters now is that a dependency must be declared in `Cargo.toml` before the compiler can find that crate. A program that writes `use rand::...` without a `rand` entry in `[dependencies]` fails to compile. The compiler reports that it cannot find the crate `rand`. Cargo never fetched a crate the manifest did not declare.

### crates.io as a consumer

crates.io is the public Rust package registry. A registry is a published catalog that Cargo can query by package name. Cargo uses it by default. The default registry exists so a package can name a library such as `rand` and Cargo can download that library without a custom server. Consuming a crate means finding it, adding it as a dependency, and building against the versions Cargo resolves. Consumption is the daily use of published libraries. Publishing is a separate workflow, introduced in the next section.

A consumer reads the crate page for the name, current version, and documentation link. docs.rs publishes the documentation for published versions. This subchapter uses crates.io to obtain libraries. The learner opens the crate page, confirms the spelling of the name and a current version, then runs `cargo add` or edits `[dependencies]`. Cargo downloads the crate and its transitive dependencies. When the name is misspelled, Cargo cannot find the package in the registry and the add or build command fails.

`cargo search` can query the registry from the command line. The crate page remains the usual place to confirm the name and version before adding a dependency.

### Publishing a crate

Publishing is the act of uploading a packaged version of a library so other people can download it by name and version requirement. crates.io is also where a library author publishes a crate for others to consume. Publishing exists so a library can be shared without sending source files by hand.

Publishing uploads a packaged version of a library so Cargo can download it by name and version requirement. After publication, docs.rs builds the crate documentation.

A published version is immutable. Immutable means that version cannot be replaced with different source under the same version number. A later change needs a new version. `cargo package` shows what would be uploaded. `cargo publish` uploads it. The package manifest needs publishing metadata such as a description and license. A description is a short summary of the crate. A license is the legal permission under which others may use the crate.

This subchapter uses crates.io as a consumer: find a crate, add it, and build. The publishing workflow, including accounts, tokens, versioning, and yanking, is taught in Chapter 09.16. The fact that matters now is that daily work consumes crates, and a published version stays the same after upload.

### `Cargo.lock`

`Cargo.toml` describes dependency requirements. `Cargo.lock` records the exact versions Cargo selected, including transitive dependencies. The lock file exists so a later build can reuse the same resolved graph. Without a lock file, a later build might select a newer compatible version that still satisfies the manifest, and two machines could compile different versions.

Cargo writes `Cargo.lock` on the first successful build and updates it when the resolved graph changes. The lock file is maintained by Cargo. The learner edits `Cargo.toml` or runs `cargo update` when the resolved versions must change. The learner runs `cargo build` after adding a dependency and then opens `Cargo.lock`. The manifest still shows the requirement, such as `rand = "0.10.1"`. The lock file shows the exact version Cargo chose, plus every transitive package.

The lock file makes a later build use the same dependency versions. `cargo update` ignores the current lock file, selects newer versions that still satisfy `Cargo.toml`, and writes a new lock file. The learner who wants a newer compatible version runs `cargo update` on purpose. Cargo then resolves again. When a hand edit makes the lock file inconsistent with the resolved graph, the next Cargo command may rewrite the file or fail to use the intended versions. The supported repair is to change `Cargo.toml` or run `cargo update`.

When in doubt, commit `Cargo.lock`. That is the default for a new package. An application such as `rs-runframe` keeps the lock file so every machine and CI job builds the same dependency graph. The lock file affects the local build. Consumers of a published library still follow `Cargo.toml` requirements. A consumer who depends on a published library does not inherit that library’s `Cargo.lock` as their own resolution; Cargo resolves the consumer’s graph from the consumer’s manifest and lock file.

### Build output

Build output is the set of files Cargo writes after compiling. Cargo writes build artifacts under `target/`. An artifact is a generated file such as a binary, a library, or intermediate compiler data. A debug build of `hello_world` produces `target/debug/hello_world`, or `target\debug\hello_world.exe` on Windows. `cargo build --release` writes to `target/release`. Debug and release profiles are covered in 00.06. A profile is a named set of compile settings. The debug profile is the default for `cargo build`.

`target/` is generated output. The manifest, lock file, and source are the project. The learner who clones a package runs `cargo build` and Cargo recreates `target/`. Committing `target/` stores generated files that every machine can rebuild. When `target/` is deleted, the next `cargo build` writes it again.

## Syntax and semantics

A Cargo build has three inputs that matter here:

1. `Cargo.toml`, written by the author
2. `Cargo.lock`, written by Cargo
3. The package source, starting at `src/main.rs` for a binary

Cargo resolves the dependency graph from the manifest and the lock file, fetches missing crates, then compiles dependencies before the local package. Compiling dependencies first is required because the local crate may call those libraries. If a dependency is missing from the manifest, the compiler cannot resolve `use` of that crate. If a version requirement cannot be satisfied, Cargo fails before a usable binary is produced. An unsatisfiable requirement is a request for a version that no available package can meet.

The compiler still decides whether the local source is valid. Cargo reports a failed compile after `rustc` rejects the crate. The learner then repairs the source or the manifest and runs the Cargo command again.

Useful commands:

```console
cargo new hello_world
cargo add rand
cargo build
cargo run
cargo check
cargo update
```

`cargo new hello_world` creates the package. `cargo add rand` writes a registry dependency. `cargo build` compiles. `cargo run` compiles and starts the binary. `cargo check` checks compilation without producing the final executable. `cargo update` refreshes locked versions inside the manifest requirements.

`cargo build` in an existing checkout is enough to fetch locked dependencies and compile. That is the same command used to build an unfamiliar Cargo package after cloning it. A checkout is a copy of a repository on disk. Cloning copies that repository from a remote.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) creates a package with `cargo new` and runs it with Cargo.
- [`02-progressive.md`](examples/02-progressive.md) adds a crates.io dependency and observes `Cargo.toml` and `Cargo.lock`.
- [`03-engineering.md`](examples/03-engineering.md) rebuilds from the lock file and then updates a dependency on purpose.

Read the theory first, then run each example. Change one dependency line, rebuild, and observe whether Cargo updates the lock file.

## Common mistakes

- **Invoking `rustc` by hand for a Cargo package.** Cargo already knows the crate root, edition, and dependencies. A manual `rustc` command skips that contract. The compiler may then fail to find crates that Cargo would have passed, or compile with the wrong edition.
- **Confusing package and crate.** The package is the unit Cargo versions and depends on. The crate is the library or binary that package builds. A dependency names a package. The compiler compiles a crate.
- **Editing `Cargo.lock` by hand.** Cargo owns that file. Change `Cargo.toml` or run `cargo update`.
- **Treating a version requirement as one exact version.** `"0.10.1"` allows compatible updates. The lock file records the exact version in use.
- **Forgetting transitive dependencies.** Adding one crate can download and compile several others. A failed fetch of a transitive package still fails the build.
- **Using crates.io only as a publishing site.** Most daily work is consuming crates. Publishing is a separate workflow, taught in Chapter 09.16.
- **Committing `target/`.** Build output is regenerated. The manifest, lock file, and source are the project.

## Engineering applications

Cargo is the normal interface to a Rust codebase:

- A repository is cloned and built with `cargo build`.
- Dependencies are declared once and fetched by Cargo, including transitive crates.
- `Cargo.lock` keeps CI and local machines on the same dependency versions.
- A library is consumed from crates.io by name and version requirement.
- Release builds use the same package with a different profile.

`rs-runframe` is a Cargo package starting at this subchapter. Chapter 00.03 initializes a runnable Cargo package in the repository, records its manifest and lock file, builds and runs it with Cargo, and tags the repository `v0.3.0`. Cargo becomes the build entry point for every later project step.

## Summary

- `rustc` compiles a crate. Cargo builds packages and manages dependencies.
- A package is source plus `Cargo.toml`. A crate is a library or binary produced by that package.
- crates.io is the default registry for consuming dependencies.
- Publishing uploads a library crate for others to consume. That workflow is taught in Chapter 09.16.
- `Cargo.toml` states version requirements. `Cargo.lock` records the exact resolved versions.
- The same Cargo commands build every conventional Rust package.
- Chapter 00.03 initializes a runnable Cargo package and tags `v0.3.0`.
