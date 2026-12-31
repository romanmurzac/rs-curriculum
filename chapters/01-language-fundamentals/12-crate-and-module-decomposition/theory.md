# Crate and module decomposition

## Introduction

A growing program is easier to change when each responsibility lives in one place. Modules group related items inside one crate. Crates split a package into a library, a binary, or extra executables. Packages, and later workspaces, split a program that other packages must depend on or that evolves as several units.

This subchapter covers splitting a Rust program across crates and modules, with clear ownership of responsibilities. Chapter 00.03 and 00.04 introduced packages, crates, `src/main.rs`, `src/lib.rs`, and the package layout. Chapter 01.11 introduced files, visibility, paths, `use`, and `pub`. Re-exports with `pub use`, restricted visibility such as `pub(crate)`, crate organization in depth, workspaces, and path dependencies are taught in Chapter 04. Workspace metadata and dependency inheritance are taught in Chapter 09. Structs belong to Chapter 03. This subchapter uses functions, constants, and modules.

Chapter 01.11 named items in a module tree. This subchapter decides which tree, crate, or package owns each responsibility.

## Core theory

### One owner for each responsibility

A responsibility is a job the program must do: name a job, accept a record, count a batch, or start the process. The code that changes for one of those reasons belongs together.

```rust
mod job {
    pub fn name() -> &'static str {
        "daily-load"
    }
}

mod batch {
    pub fn accepted_len() -> usize {
        2
    }
}

fn main() {
    println!("job {}", job::name());
    println!("accepted = {}", batch::accepted_len());
}
```

`job` owns the job name. `batch` owns the accepted count. `main` starts the program and prints the result. A later change to the job name stays in `job`. A later change to acceptance stays in `batch`.

A helper that only `batch` needs stays private in `batch`. `main` calls `batch::accepted`. Calling a private helper such as `batch::accepted_size` is `E0603`.

Sibling modules follow the same privacy rules as any other modules. `batch` can call `crate::job::name` when `name` is `pub`. A private `job::name` called from `batch` is `E0603`.

### Modules inside one crate

A crate is one compilation unit. Modules organize that crate. A small program can keep every module inline. A growing module moves to its own file, as taught in 01.11.

A file under `src/` joins the crate when a crate root or parent module declares it with `mod`. An undeclared `src/job.rs` stays outside the module tree.

A binary-only package keeps its module tree under `src/main.rs`:

```text
src/
├── main.rs
├── job.rs
└── batch.rs
```

`src/main.rs` contains `mod job;` and `mod batch;`. That layout is enough while the program has one executable and no library consumers.

Compilation starts at the crate root. Modules do not compile on their own. `use` shortens a path. `mod` loads a file.

### Library crate and binary crate

A package with both `src/lib.rs` and `src/main.rs` has two crates. The library holds the behavior that tests, examples, extra binaries, and other packages can call. The binary starts the process, reads arguments, calls the library, and reports the result.

```text
src/
├── lib.rs
├── main.rs
├── job.rs
└── batch.rs
```

The module tree belongs in the library. `src/lib.rs` declares `mod job;` and `mod batch;` and exposes the public functions the binary needs. `src/main.rs` stays small.

The binary is a separate crate. It names the library by the crate name. A package named `hello-world` produces a library crate named `hello_world`. Source code uses that underscore form:

```rust
use hello_world::run;

fn main() {
    println!("processed = {}", run());
}
```

The binary can call public library items. Private library items stay inside the library crate. Extra binaries in `src/bin/` follow the same rule: they call the library public API.

Integration tests in `tests/` also import the library. Logic that must be called from another crate belongs in `src/lib.rs`. Unit tests, integration tests, and the testing discipline are taught in Chapter 09. The layout fact that matters now is that a binary-only crate does not expose functions for `tests/` to import.

Chapter 00.04 introduced this layout. This subchapter uses it as the split between process startup and program logic.

### Extra binaries

A package can contain several binary crates. `src/bin/report.rs` produces a second executable named `report`. `src/bin/report/main.rs` produces a multi-file binary whose modules live in that directory.

Each extra binary has its own crate root and its own `main`. When the package also has `src/lib.rs`, those binaries call the library through the library crate name, the same way `src/main.rs` does. A helper binary that only prints a report still depends on the library for the report logic.

`cargo run` runs the default binary. `cargo run --bin report` runs the named binary.

### When a second package is justified

Modules split one crate. A library and a binary split one package. A second package is justified when another package must depend on that crate, or when two units should version and compile as separate packages.

A workspace can hold those packages together, with one lock file and one target directory. Membership does not create a dependency. One member depends on another only when its manifest declares that dependency. Chapter 00.04 introduced the workspace shape. Path dependencies, crate organization, and re-exports are taught in Chapter 04. Workspace inheritance is taught in Chapter 09.

A program that still fits in one package stays in one package. Modules already give that package a place for each responsibility.

### What this subchapter leaves for later

`pub use` can present a public path that differs from the internal module tree. Restricted visibility such as `pub(crate)` can share a helper across the crate while hiding it from other crates. Those forms, together with workspaces and path dependencies, are taught in Chapter 04.

A public struct can still have private fields. That rule is taught with structs in Chapter 03.

## Syntax and semantics

The compiler builds each crate from its crate root, then resolves paths, then checks privacy. Cargo chooses the crate roots from the package layout.

```rust
mod job {
    pub fn name() -> &'static str {
        "daily-load"
    }
}

mod batch {
    pub fn show() {
        println!("{}", crate::job::name());
    }
}

fn main() {
    batch::show();
}
```

`batch::show` reaches `job::name` through a public sibling path. Removing `pub` from `job::name` makes that call `E0603`.

In a library-and-binary package, `src/lib.rs` is compiled first. `src/main.rs` then links the library crate. A missing `pub` on a library function that `main` calls is the same privacy error, now across crate boundaries.

Useful commands while studying decomposition:

```console
cargo fmt
cargo check
cargo run
cargo run --bin report
```

Call a private helper from `main`, call a private sibling function from another module, add `src/job.rs` without `mod job;`, or leave important logic only in `src/main.rs` of a package that also has `src/lib.rs`, then read the compiler or Cargo result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) splits job naming and batch acceptance into two modules and lets `main` call the public functions.
- [`02-progressive.rs`](examples/02-progressive.rs) combines sibling module paths, a private helper, `use`, and `HashMap` with the types and collections from 01.08 through 01.11.
- [`03-engineering.rs`](examples/03-engineering.rs) keeps job, batch, and report responsibilities in separate modules and leaves `main` as the process entry.

Read the theory first, then compile and run each example. Remove `pub` from a sibling function, call a private helper from `main`, or move a responsibility into `main` and read the result.

## Common mistakes

- **Keeping every responsibility in `main`.** `main` starts the program. Job naming, batch acceptance, and reporting belong in the modules that own those jobs.
- **Calling a sibling function that is still private.** A function that another module must call needs `pub`.
- **Putting a helper in `main` because two modules need it.** A shared helper belongs in the module that owns the rule, or in the crate root when both modules are its children.
- **Leaving a source file undeclared.** `src/job.rs` joins the crate after `mod job;` appears in the crate root or in a parent module.
- **Defining the module tree only in `src/main.rs` after adding `src/lib.rs`.** The library owns the shared tree. The binary calls the library public API.
- **Naming a hyphenated library crate with a hyphen in source.** A package named `hello-world` is referred to as `hello_world`.
- **Creating a second package for a split that modules already provide.** A new package is for a crate that another package must depend on, or for a unit that versions on its own.
- **Expecting a workspace member to see another member automatically.** A path dependency still has to be declared. Workspaces are taught in Chapter 04 and Chapter 09.

## Engineering applications

Decomposition shows up in ordinary program structure:

- `job` owns the job name and the job-name length.
- `batch` owns acceptance, skipped records, and the private size check.
- `report` owns the printed summary.
- `main` starts the process and calls those public functions.
- A library-and-binary package moves job, batch, and report into `src/lib.rs` and its modules.
- An extra binary such as `src/bin/report.rs` reuses the same library.
- A second package appears when another program must depend on that library.

`rs-runframe` will keep process startup, job naming, batch acceptance, and reporting as separate responsibilities. Those steps need a module tree inside the crate, a library public API when a binary or test must call that logic, and a package split only when another crate must depend on it.

## Summary

- Each responsibility has one owner: a module, a crate, or a package.
- Modules split one crate. `main` starts the process and calls the public functions of those modules.
- Sibling modules call each other through public items. Private helpers stay inside the module that owns them.
- A library crate holds shared logic. A binary crate starts the process and calls the library public API.
- Extra binaries in `src/bin/` are separate crates that can reuse the same library.
- A second package is justified when another package must depend on that crate. Workspaces, path dependencies, and re-exports are taught in Chapter 04.
