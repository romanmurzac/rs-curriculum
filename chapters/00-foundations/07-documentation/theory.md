# Documentation

## Introduction

Rust documentation is generated from the source. `rustdoc` reads documentation comments, renders Markdown as HTML, and publishes a browsable API for a crate. The same comments can contain example code that `cargo test` compiles and runs. Documentation that stays next to the public API stays current when the API changes.

This subchapter covers rustdoc, documentation comments, standard library documentation, and a doctest overview. Chapter 00.05 opened local toolchain docs with `rustup doc` and package docs with `cargo doc --open`. Chapter 00.04 introduced documentation tests as a third group that `cargo test` executes. Chapter 00.08 turns documentation into part of the daily loop. Publishing a crate, including docs.rs, is taught in Chapter 09.16.

Chapter 00.06 compiled a package. This subchapter documents that package and shows how to read the standard library pages that use the same format.

## Core theory

### What generated documentation is

Generated documentation is HTML produced from comments and public items in the crate. The source remains the authority. rustdoc builds the pages. A reader then opens those pages to learn what a crate, module, type, or function is for, which signature it has, and how an example uses it.

The language and toolchain need this generator because a public API is used by people who may never open the implementation files. If the explanation lives only in a separate document, the API and the explanation drift. Keeping the comments in the source, and compiling the examples as tests, keeps the published pages tied to the crate that 00.06 already builds.

A small library uses documentation through `///` and `//!` comments plus `cargo doc --open`. rustdoc checks that the crate compiles far enough to extract the public API, renders the comments, and, when the comments contain Rust examples, prepares those examples as doctests. When a public item has no comment, the HTML still lists the item and omits a summary. When an example no longer matches the API, `cargo test` fails even though `cargo build` can still succeed.

### rustdoc

`rustdoc` is the documentation generator that ships with the Rust toolchain. It takes a crate root or a Markdown file and produces HTML, CSS, and JavaScript. The `rustc` component includes rustdoc. A default install from 00.02 therefore already has the generator.

Cargo is the usual interface:

```console
cargo doc
cargo doc --open
```

`cargo doc` invokes `rustdoc` with the crate name, the crate root, and the dependency search path. The HTML is written under `target/doc`. `--open` builds that documentation and opens it in a browser. `--no-deps` documents only the local package. A first look at a new library usually runs `cargo doc --open`, reads the crate page, then rebuilds after the comments change.

By default, rustdoc documents publicly reachable items. A private function stays out of the generated pages. A public function in a private module is also omitted, because callers cannot reach it. `--document-private-items` includes non-public items. Cargo enables that flag by default when documenting a binary target, because a binary’s own items are the program’s implementation surface. A library crate is the usual documentation surface. Consumers of a published crate read the library API. A package that keeps reusable behavior in `src/lib.rs`, as covered in 00.04, has a public API that rustdoc can present.

The minimal example in this subchapter documents `add_one` and leaves the helper `increment` private. The generated crate page lists `add_one`. `increment` is omitted. Documenting a private function and expecting it on the crate page therefore fails that default visibility check.

`cargo doc --verbose` prints the `rustdoc` invocation Cargo uses. The verbose line names the crate, the crate root, and the output path. `rustdoc src/lib.rs --crate-name docs_lib` generates documentation without Cargo. Cargo remains the normal path because it sets the crate name, output directory, and dependency paths.

A failed `cargo doc` usually means the crate itself failed to compile. rustdoc needs a crate the compiler can analyze. Fix the diagnostics from 00.06 first, then rebuild the documentation.

rustdoc checks the crate root, the public items reachable from that root, and the documentation comments attached to those items. It then writes one HTML tree under `target/doc/<crate>/`. Opening that tree shows the crate page first. From there the reader follows a public function, type, or module. A second `cargo doc` rebuilds the pages after the comments change. Stale HTML under `target/doc` is possible if the comments changed and the command was skipped, which is why the daily loop in 00.08 rebuilds documentation when the public API changes.

`--no-deps` is useful when the local crate page is the review target. The default `cargo doc` also builds dependency pages, which takes longer and fills `target/doc` with every crate this package compiled. Both commands use the versions recorded for that build.

### Documentation comments

Ordinary comments start with `//` or sit between `/*` and `*/`. The compiler ignores them as program text, and rustdoc leaves them out of the generated pages. Documentation comments use `///` or `//!` and support Markdown. rustdoc needs those distinct comment forms so API text can be extracted while ordinary notes stay in the source for the implementer.

`///` is an outer documentation comment. It documents the item that follows it:

```rust
/// Adds one to the number given.
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

A small command uses that comment by running `cargo doc --open`. The `add_one` page then shows the summary `Adds one to the number given.` Using `//` in that place leaves the function undocumented on the crate page even though the function still compiles.

`//!` is an inner documentation comment. It documents the item that contains it. Crate-level documentation uses `//!` at the top of the crate root, usually `src/lib.rs`:

```rust
//! A small library that adds one to a number.

/// Adds one to the number given.
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

The crate front page then shows `A small library that adds one to a number.` above the public items. Crate-level `//!` comments belong at the top of the crate root. Placing them after the first item documents a later enclosing item, or fails to appear as the crate summary the reader expected.

The first paragraph of an item’s documentation is the summary. rustdoc reuses that summary in search results and module listings. A useful comment starts with one sentence that says what the item is for, then adds detail, then an example. A summary that starts mid-thought is hard to scan in a module listing, so the first sentence carries the item’s purpose.

Common Markdown headings in Rust documentation:

| Heading | What it describes |
|---|---|
| `# Examples` | Runnable or illustrative uses of the item |
| `# Panics` | Conditions that cause a panic |
| `# Errors` | `Result` failures and when they occur |
| `# Safety` | Invariants an `unsafe` caller must uphold |

Most items need a summary and an example. The other headings appear when the item has those behaviors. `Result` and `unsafe` belong later in the curriculum. The heading names are part of the documentation convention now. `# Examples` is the heading rustdoc and readers look for when they want a use of the item. A fenced Rust block under that heading is also a doctest, which this subchapter explains below.

Intra-doc links point at other documented items by path:

```rust
/// Returns a [`Vec`] of values.
pub fn values() -> Vec<i32> {
    vec![1, 2, 3]
}
```

rustdoc turns `[`Vec`]` into a link to the `Vec` page when that name is in scope. A missing or misspelled path stays unlinked, so the reader sees the backticks and no jump to the type page.

The `missing_docs` lint reports public items that have no documentation. It is allowed by default. A crate can deny it:

```rust
#![deny(missing_docs)]
```

With that attribute, `cargo build` fails when a public item such as `double` has no `///` comment. The diagnostic is `missing documentation for a function`. Restoring the comment lets the build succeed. The engineering example in this subchapter uses this lint on a small public API.

Markdown in a documentation comment is rendered on the HTML page. A heading such as `# Examples` becomes a section heading. A fenced block becomes a code block. Backticks around a name become inline code. The compiler still treats the whole comment as documentation attached to the item. A documentation comment with no following item is a syntax error, because `///` must document the next item and `//!` must sit inside the item it documents.

`///` documents the following item. `//!` documents the enclosing crate or module. Using `///` at the top of `src/lib.rs` documents the first item in the file, and the crate page then lacks the crate summary. Using `//!` after `pub fn add_one` attaches crate-level text at the wrong place. The crate-level comments therefore sit at the top of the crate root, before the first item.

### Standard library documentation

The standard library is documented with rustdoc. The same comment forms, summaries, examples, and type pages used for a local crate are used for `std`. Reading those pages is therefore the same skill as reading the HTML `cargo doc` just produced.

`rustup doc --std` opens the local copy. `rustup doc std::vec::Vec` opens one item. The same pages are published at [https://doc.rust-lang.org/std/](https://doc.rust-lang.org/std/). Local pages match the installed toolchain from 00.05. The online pages match the published `std` documentation for that release channel.

The `std` crate page explains how to read that documentation:

- Search finds an item when the name is already known.
- Modules such as `std::env` and `std::collections` group related APIs.
- Primitive types such as `char`, `str`, and `[T]` list methods implemented for those types.
- The prelude lists items imported into every module.
- Standard macros such as `println!` and `vec!` are listed on the crate page.

A type page, such as `Vec`, shows the public signature, a description, examples, and the methods of that type. The Summary button collapses the prose. The Source link opens the implementation. A first lookup of `Vec` therefore has a path: open the page, read the summary, read the signature, copy an example, and follow a method name when the needed operation is already named.

`std` is available to every crate by default. A dependency from crates.io has its own rustdoc pages. docs.rs publishes those pages for published versions, as introduced in 00.03. `cargo doc` builds local pages for the package and for the dependency versions recorded in that build. Looking only at an online dependency page can show a newer version than the lock file selected, so the local `target/doc` pages remain the pages for this build.

The skill that matters here is reading a rustdoc page: find the item, read the summary, read the signature, copy an example, and follow links to related types.

### Doctest overview

A code block in a documentation comment is a documentation test, or doctest. rustdoc extracts the block, compiles it, and runs it. Doctests exist so an example in the public documentation stays honest: if the API changes and the example is left behind, the test runner fails.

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

A fenced block with no language tag is treated as Rust. `cargo test` runs unit tests, integration tests, and doctests. `cargo test --doc` runs only the library’s documentation tests. The progressive example in this subchapter uses `docs_lib::add_one` inside the example so the doctest calls the documented crate by name.

A doctest passes when it compiles and runs without panicking. `assert_eq!` is the usual way to check a result. rustdoc wraps a short example in `fn main` and injects `extern crate` for the documented library, so the example can omit those lines. Changing `assert_eq!(6, answer);` to `assert_eq!(7, answer);` makes the doctest fail, because the example and the function no longer agree.

Lines that start with `# ` are hidden in the rendered HTML and still compiled. That keeps setup code out of the reader’s view. The hidden lines still have to compile. A broken hidden line fails the doctest even when the visible example looks complete.

A few code-fence attributes change how a doctest is checked:

| Attribute | Effect |
|---|---|
| `no_run` | Compile the example and skip running it |
| `should_panic` | The example must panic |
| `compile_fail` | The example must fail to compile |
| `ignore` | Highlight the block and skip the test |
| `text` | Treat the block as text, not as a Rust test |

`no_run` is for examples that compile and would block or need an environment the test runner should leave unexecuted, such as a program that waits for input. `should_panic` is for an example whose documented behavior is a panic. `compile_fail` is for an example that shows source the compiler should reject. `ignore` highlights the block and skips the test. `text` tells rustdoc the block is prose or output and skips treating it as a Rust test.

`ignore` is a last resort. An incomplete snippet that is not meant to run can use `text`. A real example stays a doctest so it cannot drift from the API. Writing a fenced Rust block and then marking it `ignore` leaves the example untested, so a later API change goes unnoticed.

Doctests can call only the public API of the library. Private items stay in unit tests beside the code, as covered in 00.04. A doctest is a separate crate, so a call to a private helper fails to compile even when a unit test in `src/` could call that helper. Writing tests as a discipline belongs later in the curriculum. This subchapter covers the documentation role of those examples: they show how to use the item, and `cargo test` checks that the examples still work.

A small doctest run has a visible shape. `cargo test --doc` prints a documentation-test section and names each example by the item it belongs to, such as `docs_lib::add_one`. A passing run reports that the doctest passed. A failing assertion reports the example’s panic or assertion message. A compile failure inside the example reports that the snippet no longer builds against the current public API. `cargo test` includes that same doctest group after unit tests and integration tests, as 00.04 introduced.

An ordinary `cargo build` leaves doctests unexecuted. The documentation HTML can still render a broken example. The test command is the check that the example and the API still agree. That is why documentation work ends with `cargo test --doc` after `cargo doc --open`.

## Syntax and semantics

Documentation has these inputs:

1. The crate root and the public items it exposes
2. `//!` comments on the crate or module
3. `///` comments on public items
4. Markdown, including fenced Rust examples

`cargo doc` renders those comments. `cargo test` compiles the examples. A public item with no comment still appears in the HTML, without a summary. A broken example fails the doctest even when `cargo build` succeeds. A crate that fails to compile produces no updated documentation until the compiler diagnostics are fixed.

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

A successful documentation pass looks like this: the crate page shows the `//!` summary, each public item page shows its `///` summary, `cargo test --doc` reports that the examples passed, and `target/doc` contains the HTML. A failed pass names the missing piece: a compile error, an undocumented public item under `#![deny(missing_docs)]`, or a doctest whose example no longer matches the API.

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

`rs-runframe` uses the same documentation model. This subchapter adds crate-level documentation and tags `v0.7.0`. The crate root receives `//!` comments that explain the library’s purpose. Public items keep `///` summaries, and `cargo doc` builds the HTML from that compiled library. Debug and release builds from 00.06 remain the compile checks that must succeed before rustdoc can present the API.

## Summary

- `rustdoc` generates HTML documentation from documentation comments. `cargo doc --open` writes that HTML under `target/doc` and opens it.
- `///` documents the following item. `//!` documents the crate or module that contains the comment. Crate-level `//!` comments sit at the top of the crate root.
- Standard library documentation is rustdoc output. Search, module pages, type pages, and examples are the reading path.
- Fenced Rust examples in documentation comments are doctests. `cargo test` and `cargo test --doc` compile and run them. The attributes `no_run`, `should_panic`, `compile_fail`, `ignore`, and `text` change how a block is checked.
- Public API documentation stays next to the code, and the examples stay honest because the test runner executes them.
- `#![deny(missing_docs)]` turns an undocumented public item into a build error.
