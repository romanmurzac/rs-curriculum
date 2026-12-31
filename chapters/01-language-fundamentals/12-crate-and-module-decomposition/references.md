# 01.12 - References

These sources support the crate and module decomposition lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Packages, Crates, and Modules"
https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
Used for grouping related functionality, separating distinct features, splitting a growing program into modules and then files, and extracting parts into separate crates. Workspaces are taught in Chapter 04 and Chapter 09.

The Rust Programming Language, "Packages and Crates"
https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html
Used for a crate as the unit the compiler builds, binary and library crate roots, a package with both `src/main.rs` and `src/lib.rs`, and extra binaries in `src/bin/`. Packages and crate targets were taught in 00.03 and 00.04.

The Rust Programming Language, "Control Scope and Privacy with Modules", section "Grouping Related Code in Modules"
https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html
Used for grouping related definitions in modules so a reader can find the code for one feature, and for private items as implementation details. Module syntax was taught in 01.11.

The Rust Programming Language, "Paths for Referring to an Item in the Module Tree", section "Best Practices for Packages with a Binary and a Library"
https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
Used for keeping the module tree in `src/lib.rs`, calling public library items from the binary through the package crate name, and treating the binary as a client of the library public API. Public struct fields are taught in Chapter 03.

The Rust Programming Language, "Separating Modules into Different Files"
https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html
Used for moving a growing module to its own file while keeping the same module tree. File lookup was taught in 01.11.

The Rust Programming Language, "Test Organization", section "Integration Tests for Binary Crates"
https://doc.rust-lang.org/book/ch11-03-test-organization.html
Used for a binary-only crate that does not expose functions for `tests/` to import, and for putting shared logic in `src/lib.rs` so another crate can call it. Writing tests is taught in Chapter 09.

The Rust Programming Language, "An I/O Project: Building a Command Line Program"
https://doc.rust-lang.org/book/ch12-00-an-io-project.html
Used for organizing a command-line program with the module system from Chapter 7. File I/O and error handling in that project are taught later.

The Rust Programming Language, "Refactoring to Improve Modularity and Error Handling", sections "Separating Concerns in Binary Projects", "Extracting Logic from `main`", and "Splitting Code into a Library Crate"
https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html
Used for keeping `main` responsible for startup, moving program logic into `src/lib.rs`, and calling a public library function from the binary. Error-handling details on that page are taught in Chapter 03. Structs used for configuration are also taught in Chapter 03.

The Rust Programming Language, "Cargo Workspaces"
https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html
Used for splitting a growing library into further packages, declaring a path dependency, and the rule that workspace membership does not create a dependency. Workspace layout was introduced in 00.04. Path dependencies and crate organization in depth are taught in Chapter 04.

The Cargo Book, "Package Layout"
https://doc.rust-lang.org/cargo/guide/project-layout.html
Used for `src/lib.rs`, `src/main.rs`, extra binaries in `src/bin/`, and a multi-file binary under `src/bin/name/main.rs`. Package layout was taught in 00.04.

The Cargo Book, "Cargo Targets", sections "Library", "Binaries", and "Target auto-discovery"
https://doc.rust-lang.org/cargo/reference/cargo-targets.html
Used for one library per package, the library crate name with hyphens replaced by underscores, binaries that call the package library public API, and extra binary targets. Integration tests as separate crates were introduced in 00.04.

The Cargo Book, "`cargo run`", section "Target Selection"
https://doc.rust-lang.org/cargo/commands/cargo-run.html
Used for `cargo run` on the default binary and `cargo run --bin` for a named binary.

The Cargo Book, Appendix, "Glossary", entries "Package", "Crate", "Module", and "Workspace"
https://doc.rust-lang.org/cargo/appendix/glossary.html
Used for a crate as a library or executable whose source may be divided into modules, and for a package as the unit that contains those crates.

The Cargo Book, "Workspaces"
https://doc.rust-lang.org/cargo/reference/workspaces.html
Used for members that share one lock file and one target directory. Workspace inheritance is taught in Chapter 09.

The Rust Reference, "Crates and source files"
https://doc.rust-lang.org/reference/crates-and-source-files.html
Used for a crate as one compilation unit with a tree of modules, one crate root file, and other source files loaded as modules.

The Rust Reference, "Modules", section "Module source filenames"
https://doc.rust-lang.org/reference/items/modules.html
Used for a module without a body loaded from a file whose path mirrors the module path. File lookup was taught in 01.11.

The Rust Reference, "Visibility and privacy"
https://doc.rust-lang.org/reference/visibility-and-privacy.html
Used for private-by-default items and for a public path that remains visible from the crate root down to the item. Restricted visibility and re-exports are taught in Chapter 04.

Rust By Example, "Crates"
https://doc.rust-lang.org/rust-by-example/crates.html
Used for a crate as the compilation unit, modules loaded from `mod` declarations, and crates compiled as a binary or a library.

Rust By Example, "Creating a Library"
https://doc.rust-lang.org/rust-by-example/crates/lib.html
Used for a library crate with public functions and private helpers.

Rust By Example, "Using a Library"
https://doc.rust-lang.org/rust-by-example/crates/using_lib.html
Used for calling a public library function from another crate, and for a private library function that the other crate cannot call. Cargo links the package library for the binary; the `--extern` form on this page is the `rustc` equivalent.

Rust By Example, "File hierarchy"
https://doc.rust-lang.org/rust-by-example/mod/split.html
Used for a crate root that loads module files with `mod`. File layout was taught in 01.11.

rustc error codes, "E0603"
https://doc.rust-lang.org/error_codes/E0603.html
Used for a private item used outside its module, including a private sibling function and a private helper called from `main`.

## Books

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules", sections "Modules", "Modules in Separate Files", "Turning a Program into a Library", "The src/bin Directory", and "Workspaces"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for modules as organization inside a crate, moving a module to a file, factoring shared code into a library, extra binaries that call that library, and a later split into several packages. Re-exports and workspace details are taught later.

Rust in Action, Chapter 7, "Files and storage", section "Introducing actionkv v1: An in-memory key-value store with a command-line interface"
https://www.rustinaction.com/
Used for a library crate with `src/lib.rs` and executables that share that library.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
