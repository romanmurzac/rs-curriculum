# Documentation

## Introduction

Rust documentation is generated from the source. `rustdoc` reads documentation comments, renders Markdown as HTML, and publishes a browsable API for a crate. The same comments can contain example code that `cargo test` compiles and runs. Documentation that stays next to the public API stays current when the API changes.

This subchapter covers rustdoc, documentation comments, standard library documentation, and a doctest overview. Chapter 00.05 opened local toolchain docs with `rustup doc` and package docs with `cargo doc --open`. Chapter 00.04 introduced documentation tests as a third group that `cargo test` executes. Chapter 00.08 turns documentation into part of the daily loop. Publishing a crate, including docs.rs, is taught in Chapter 09.16.

Chapter 00.06 compiled a package. This subchapter documents that package and shows how to read the standard library pages that use the same format.

## Core theory

### rustdoc

`rustdoc` is the documentation generator that ships with the Rust toolchain. It takes a crate root or a Markdown file and produces HTML, CSS, and JavaScript.

Cargo is the usual interface:

```console
cargo doc
cargo doc --open
```

`cargo doc` invokes `rustdoc` with the crate name, the crate root, and the dependency search path. The HTML is written under `target/doc`. `--open` builds that documentation and opens it in a browser. `--no-deps` documents only the local package.

By default, rustdoc documents publicly reachable items. A private function stays out of the generated pages. A public function in a private module is also omitted, because callers cannot reach it. `--document-private-items` includes non-public items. Cargo enables that flag by default when documenting a binary target.

A library crate is the usual documentation surface. Consumers of a published crate read the library API. A package that keeps reusable behavior in `src/lib.rs`, as covered in 00.04, has a public API that rustdoc can present.

`cargo doc --verbose` prints the `rustdoc` invocation Cargo uses.

### Documentation comments

Ordinary comments start with `//` or sit between `/*` and `*/`. Documentation comments use `///` or `//!` and support Markdown.

`///` is an outer documentation comment. It documents the item that follows it:

```rust
/// Adds one to the number given.
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

`//!` is an inner documentation comment. It documents the item that contains it. Crate-level documentation uses `//!` at the top of the crate root, usually `src/lib.rs`:

```rust
//! A small library that adds one to a number.

/// Adds one to the number given.
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

The first paragraph of an item’s documentation is the summary. rustdoc reuses that summary in search results and module listings. A useful comment starts with one sentence that says what the item is for, then adds detail, then an example.

Common Markdown headings in Rust documentation:

| Heading | What it describes |
|---|---|
| `# Examples` | Runnable or illustrative uses of the item |
| `# Panics` | Conditions that cause a panic |
| `# Errors` | `Result` failures and when they occur |
| `# Safety` | Invariants an `unsafe` caller must uphold |

Most items need a summary and an example. The other headings appear when the item has those behaviors. `Result` and `unsafe` belong later in the curriculum. The heading names are part of the documentation convention now.

Intra-doc links point at other documented items by path:

```rust
/// Returns a [`Vec`] of values.
pub fn values() -> Vec<i32> {
    vec![1, 2, 3]
}
```

rustdoc turns `[`Vec`]` into a link to the `Vec` page when that name is in scope.

The `missing_docs` lint reports public items that have no documentation. It is allowed by default. A crate can deny it:

```rust
#![deny(missing_docs)]
```

### Standard library documentation

The standard library is documented with rustdoc. `rustup doc --std` opens the local copy. `rustup doc std::vec::Vec` opens one item. The same pages are published at [https://doc.rust-lang.org/std/](https://doc.rust-lang.org/std/).

The `std` crate page explains how to read that documentation:

- Search finds an item when the name is already known.
- Modules such as `std::env` and `std::collections` group related APIs.
- Primitive types such as `char`, `str`, and `[T]` list methods implemented for those types.
- The prelude lists items imported into every module.
- Standard macros such as `println!` and `vec!` are listed on the crate page.

A type page, such as `Vec`, shows the public signature, a description, examples, and the methods of that type. The Summary button collapses the prose. The Source link opens the implementation.

`std` is available to every crate by default. A dependency from crates.io has its own rustdoc pages. docs.rs publishes those pages for published versions, as introduced in 00.03. `cargo doc` builds local pages for the package and for the dependency versions recorded in that build.

The skill that matters here is reading a rustdoc page: find the item, read the summary, read the signature, copy an example, and follow links to related types.

### Doctest overview

A code block in a documentation comment is a documentation test, or doctest. rustdoc extracts the block, compiles it, and runs it.

````rust
/// Adds one to the number given.
///
/// # Examples
///
/// ```
/// let arg = 5;
/// let answer = docs_lib::add_one(arg);
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}
````

A fenced block with no language tag is treated as Rust. `cargo test` runs unit tests, integration tests, and doctests. `cargo test --doc` runs only the library’s documentation tests.

A doctest passes when it compiles and runs without panicking. `assert_eq!` is the usual way to check a result. rustdoc wraps a short example in `fn main` and injects `extern crate` for the documented library, so the example can omit those lines.

Lines that start with `# ` are hidden in the rendered HTML and still compiled. That keeps setup code out of the reader’s view.

A few code-fence attributes change how a doctest is checked:

| Attribute | Effect |
|---|---|
| `no_run` | Compile the example and skip running it |
| `should_panic` | The example must panic |
| `compile_fail` | The example must fail to compile |
| `ignore` | Highlight the block and skip the test |
| `text` | Treat the block as text, not as a Rust test |

`ignore` is a last resort. An incomplete snippet that is not meant to run can use `text`. A real example stays a doctest so it cannot drift from the API.

Doctests can call only the public API of the library. Private items stay in unit tests beside the code, as covered in 00.04. Writing tests as a discipline belongs later in the curriculum. This subchapter covers the documentation role of those examples: they show how to use the item, and `cargo test` checks that the examples still work.

## Syntax and semantics

Documentation has these inputs:

1. The crate root and the public items it exposes
2. `//!` comments on the crate or module
3. `///` comments on public items
4. Markdown, including fenced Rust examples

`cargo doc` renders those comments. `cargo test` compiles the examples. A public item with no comment still appears in the HTML, without a summary. A broken example fails the doctest even when `cargo build` succeeds.

Useful commands:

```console
cargo doc
cargo doc --open
cargo doc --no-deps
cargo test
cargo test --doc
rustup doc --std
rustup doc std::vec::Vec
```

`rustdoc src/lib.rs --crate-name docs_lib` generates documentation without Cargo. Cargo remains the normal path because it sets the crate name, output directory, and dependency paths.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) documents a public function and opens the generated HTML with `cargo doc --open`.
- [`02-progressive.md`](examples/02-progressive.md) adds crate-level documentation, reads a standard library page, and runs the example as a doctest.
- [`03-engineering.md`](examples/03-engineering.md) documents a small library API, keeps examples as doctests, and uses `#![deny(missing_docs)]`.

Read the theory first, then run each example. Change one comment or one example line, rebuild the docs, and rerun `cargo test --doc`.

## Common mistakes

- **Using `//` for API documentation.** rustdoc reads `///` and `//!`. Ordinary comments stay in the source and do not appear in the generated pages.
- **Documenting a private function and expecting it on the crate page.** rustdoc publishes publicly reachable items by default.
- **Putting crate documentation after the first item.** Crate-level `//!` comments belong at the top of the crate root.
- **Writing examples that never run.** A fenced Rust block is a doctest. `cargo test` fails when that example no longer matches the API.
- **Calling private items from a doctest.** A doctest is a separate crate. Private helpers belong in unit tests.
- **Skipping the standard library pages.** `rustup doc --std` is the local API reference for types and functions the language ships with.
- **Treating `cargo doc` as a publishing step.** Local HTML under `target/doc` is the package documentation. Publishing and docs.rs belong to Chapter 09.16.

## Engineering applications

A maintainable Rust library documents the public API in the source:

- Crate-level `//!` comments explain the purpose of the crate.
- Every public item has a `///` summary.
- Examples live in `# Examples` and run as doctests.
- `cargo doc --open` is the local review of the generated pages.
- `cargo test --doc` checks that those examples still compile and pass.
- Standard library and dependency APIs are read from rustdoc pages, locally or on docs.rs.

`rs-runframe` uses the same documentation model. Later project work documents public items and keeps examples runnable with these commands.

## Summary

- `rustdoc` generates HTML documentation from documentation comments. `cargo doc --open` writes that HTML under `target/doc` and opens it.
- `///` documents the following item. `//!` documents the crate or module that contains the comment.
- Standard library documentation is rustdoc output. Search, module pages, type pages, and examples are the reading path.
- Fenced Rust examples in documentation comments are doctests. `cargo test` and `cargo test --doc` compile and run them.
- Public API documentation stays next to the code, and the examples stay honest because the test runner executes them.
