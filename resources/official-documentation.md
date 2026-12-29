# Official documentation

This catalog lists the official Rust documentation used by `rs-curriculum`.

Source selection and citation rules are defined in [docs/references-policy.md](../docs/references-policy.md). Books and unofficial material are cataloged separately in [books.md](books.md) and [external-resources.md](external-resources.md).

Subchapter `references.md` files cite a specific section, chapter, or module from these sources.

The index of official Rust documentation is [https://doc.rust-lang.org/](https://doc.rust-lang.org/). Local copies are available with `rustup doc`.

## Language and standard library

| Source | URL | Use in this curriculum |
|---|---|---|
| The Rust Programming Language | [https://doc.rust-lang.org/book/](https://doc.rust-lang.org/book/) | Primary language introduction and chapter-level orientation |
| The Rust Reference | [https://doc.rust-lang.org/reference/](https://doc.rust-lang.org/reference/) | Language rules, types, unsafety, macros, ABI, and the memory model |
| The Rustonomicon | [https://doc.rust-lang.org/nomicon/](https://doc.rust-lang.org/nomicon/) | Unsafe Rust, layout, FFI, and soundness |
| The Standard Library | [https://doc.rust-lang.org/std/](https://doc.rust-lang.org/std/) | API documentation for `std`, `core`, and `alloc` |
| The Rust Edition Guide | [https://doc.rust-lang.org/edition-guide/](https://doc.rust-lang.org/edition-guide/) | Editions, migration, and compatibility |
| Rust By Example | [https://doc.rust-lang.org/rust-by-example/](https://doc.rust-lang.org/rust-by-example/) | Secondary official examples; not a substitute for curriculum lessons |
| Rust release notes | [https://doc.rust-lang.org/releases.html](https://doc.rust-lang.org/releases.html) | Toolchain and language change history |
| rustc error codes | [https://doc.rust-lang.org/error_codes/error-index.html](https://doc.rust-lang.org/error_codes/error-index.html) | Extended compiler diagnostics |

## Tooling

| Source | URL | Use in this curriculum |
|---|---|---|
| The rustup book | [https://rust-lang.github.io/rustup/](https://rust-lang.github.io/rustup/) | Installation, toolchains, components, and targets |
| The Cargo Book | [https://doc.rust-lang.org/cargo/](https://doc.rust-lang.org/cargo/) | Packages, dependencies, features, workspaces, and Cargo commands |
| The rustc book | [https://doc.rust-lang.org/rustc/](https://doc.rust-lang.org/rustc/) | Compiler usage, profiles, and `rustc` options |
| The rustdoc book | [https://doc.rust-lang.org/rustdoc/](https://doc.rust-lang.org/rustdoc/) | Documentation comments, doctests, and `cargo doc` |
| The Clippy book | [https://doc.rust-lang.org/clippy/](https://doc.rust-lang.org/clippy/) | Lint groups and Clippy usage |
| The Rust Style Guide | [https://doc.rust-lang.org/style-guide/](https://doc.rust-lang.org/style-guide/) | Formatting rules behind `rustfmt` |
| crates.io | [https://crates.io/](https://crates.io/) | Consuming published crates |
| docs.rs | [https://docs.rs/](https://docs.rs/) | Documentation for published crate versions |

## Async and advanced official material

| Source | URL | Use in this curriculum |
|---|---|---|
| Asynchronous Programming in Rust | [https://rust-lang.github.io/async-book/](https://rust-lang.github.io/async-book/) | Async fundamentals through Chapter 06 and later runtime work |
| The Unstable Book | [https://doc.rust-lang.org/unstable-book/](https://doc.rust-lang.org/unstable-book/) | Nightly-only features; cite only when a topic is explicitly marked unstable |

The Unstable Book is not part of the core stable path.

## How to cite from this catalog

A subchapter reference looks like this:

```text
The Rust Programming Language, "Understanding Ownership"
https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
Used for the ownership rules introduced in 02.02.
```

Citations use the source title from this catalog, so they trace back here.
