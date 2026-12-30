# 00.04 - References

These sources support the project-structure lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Cargo Book, "Package Layout"
https://doc.rust-lang.org/cargo/guide/project-layout.html
Used for the conventional placement of `src/`, `src/bin/`, `examples/`, and `tests/`.

The Cargo Book, "Cargo Targets", sections "Library", "Binaries", "Examples", and "Target auto-discovery"
https://doc.rust-lang.org/cargo/reference/cargo-targets.html
Used for crate roots, the one-library rule, extra binaries, examples, and layout-based target discovery.

The Cargo Book, "Cargo Targets", section "Tests"
https://doc.rust-lang.org/cargo/reference/cargo-targets.html
Used for unit tests, integration tests, `tests/common/mod.rs`, and documentation tests as a third group.

The Cargo Book, "Tests"
https://doc.rust-lang.org/cargo/guide/tests.html
Used for `cargo test`, compiling examples, and running documentation tests.

The Cargo Book, "`cargo new`"
https://doc.rust-lang.org/cargo/commands/cargo-new.html
Used for creating a binary package and for `cargo new --lib`.

The Cargo Book, "`cargo run`", sections "Package Selection" and "Target Selection"
https://doc.rust-lang.org/cargo/commands/cargo-run.html
Used for `cargo run`, `--bin`, `--example`, and `-p` in a workspace.

The Cargo Book, "`cargo test`", section "Package Selection"
https://doc.rust-lang.org/cargo/commands/cargo-test.html
Used for `cargo test -p` and `cargo test --workspace`.

The Cargo Book, "Workspaces"
https://doc.rust-lang.org/cargo/reference/workspaces.html
Used for members, the shared lock file, the shared `target/` directory, virtual workspaces, and package selection.

The Cargo Book, Appendix, "Glossary", entries "Package", "Crate", "Module", "Target", and "Workspace"
https://doc.rust-lang.org/cargo/appendix/glossary.html
Used for the distinction among a package, a crate, a module, a Cargo target, and a workspace.

The Rust Programming Language, "Packages and Crates"
https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html
Used for binary crates, library crates, crate roots, and packages with both `src/main.rs` and `src/lib.rs`.

The Rust Programming Language, "Control Scope and Privacy with Modules", section "Modules Cheat Sheet"
https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html
Used for the modules overview: crate roots, `mod`, file lookup, `pub`, and `use`.

The Rust Programming Language, "Separating Modules into Different Files"
https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html
Used for loading module files with `mod` and for the `module.rs` and `module/mod.rs` paths.

The Rust Programming Language, "Test Organization"
https://doc.rust-lang.org/book/ch11-03-test-organization.html
Used for unit tests, integration tests, `tests/common/mod.rs`, and testing through a library crate.

The Rust Programming Language, "Refactoring to Improve Modularity and Error Handling"
https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html
Used for moving reusable behavior into `src/lib.rs` and keeping `src/main.rs` small.

The Rust Programming Language, "Cargo Workspaces"
https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html
Used for creating a virtual workspace, path dependencies, one lock file, one target directory, and `cargo run -p`.

## Books

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules", sections "Modules in Separate Files", "The src/bin Directory", and "Workspaces"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for crate layout, extra binaries, module files, and workspaces that share a lock file and a target directory.

Rust in Action, Chapter 7, "Files and storage", section "Introducing actionkv v1: An in-memory key-value store with a command-line interface"
https://www.rustinaction.com/
Used for a library crate with `src/lib.rs` and executables that share that library.
