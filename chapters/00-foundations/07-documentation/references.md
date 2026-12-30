# 00.07 - References

These sources support the documentation lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The rustdoc book, "What is rustdoc?", sections "Basic usage", "Using rustdoc with Cargo", and "Outer and inner documentation"
https://doc.rust-lang.org/rustdoc/what-is-rustdoc.html
Used for `rustdoc`, `cargo doc --open`, public-item defaults, `///`, and `//!`.

The rustdoc book, "How to write documentation", sections "Getting Started", "Documenting components", and "Markdown"
https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html
Used for crate-level `//!` comments, item summaries, `# Examples`, `# Panics`, and Markdown in documentation comments.

The rustdoc book, "Linking to items by name"
https://doc.rust-lang.org/rustdoc/write-documentation/linking-to-items-by-name.html
Used for intra-doc links such as `[`Vec`]`.

The rustdoc book, "Documentation tests"
https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html
Used for doctest extraction, hidden `#` lines, `no_run`, `should_panic`, `compile_fail`, `ignore`, and public-API doctests.

The rustdoc book, "Command-line arguments", sections "`--document-private-items`" and "`--test`"
https://doc.rust-lang.org/rustdoc/command-line-arguments.html
Used for documenting private items and for running documentation tests with `rustdoc --test`.

The Cargo Book, "`cargo doc`"
https://doc.rust-lang.org/cargo/commands/cargo-doc.html
Used for `target/doc`, `--open`, `--no-deps`, and `--document-private-items` on binary targets.

The Cargo Book, "`cargo test`", sections "Documentation tests" and "`--doc`"
https://doc.rust-lang.org/cargo/commands/cargo-test.html
Used for running library doctests with `cargo test` and `cargo test --doc`.

The Cargo Book, "`cargo new`", option "`--lib`"
https://doc.rust-lang.org/cargo/commands/cargo-new.html
Used for creating the library packages in the examples.

The Rust Programming Language, "Publishing a Crate to Crates.io", section "Making Useful Documentation Comments"
https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html
Used for `///` and `//!` comments, `# Examples`, `cargo doc --open`, and documentation comments as tests. Publishing itself is taught in Chapter 09.16.

The Rust Programming Language, "Installation", section "Reading the Local Documentation"
https://doc.rust-lang.org/book/ch01-01-installation.html
Used for `rustup doc` and the standard library API documentation.

The rustup book, "Components"
https://rust-lang.github.io/rustup/concepts/components.html
Used for `rust-docs`, `rustup doc`, and the fact that the `rustc` component includes rustdoc.

The Standard Library, crate `std`, section "How to read this documentation"
https://doc.rust-lang.org/std/
Used for searching `std` pages, modules, primitive types, the prelude, standard macros, and the Source link.

The Standard Library, `std::vec::Vec`
https://doc.rust-lang.org/std/vec/struct.Vec.html
Used as the type page opened in the progressive example.

The rustc book, "Allow-by-default Lints", "`missing_docs`"
https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html
Used for the `missing_docs` lint and `#![deny(missing_docs)]` in the engineering example.

docs.rs
https://docs.rs/
Used for published crate documentation after a crate is available on crates.io. Publishing is taught in Chapter 09.16.

## Books

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules", sections "Documentation" and "Doc-Tests"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for `cargo doc --no-deps --open`, `///` and `//!` comments, intra-doc links, and documentation tests.

Rust in Action, Chapter 2, "Language foundations", sections "Generating the third-party crate documentation locally" and "Managing Rust toolchains with rustup"
https://www.rustinaction.com/
Used for `cargo doc`, local dependency documentation, and `rustup doc`.

Rust in Action, Chapter 3, "Compound data types", sections "Creating inline documentation for your projects", "Using rustdoc to render docs for a single source file", and "Using cargo to render docs for a crate and its dependencies"
https://www.rustinaction.com/
Used for `///`, `//!`, `rustdoc` on a source file, `cargo doc --open`, `--no-deps`, and Markdown in documentation comments.
