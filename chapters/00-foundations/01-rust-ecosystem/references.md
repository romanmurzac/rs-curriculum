# 00.01 - References

These sources support the Rust ecosystem lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Introduction"
https://doc.rust-lang.org/book/ch00-00-introduction.html
Used for Rust's design goals, the compiler as gatekeeper, production use cases, and the surrounding developer tools.

The Rust Programming Language, "Hello, World!"
https://doc.rust-lang.org/book/ch01-02-hello-world.html
Used for the first complete program, `main`, `println!`, and the compile-then-run model.

The Rust Programming Language, Appendix G, "How Rust is Made and “Nightly Rust”", section "Stability Without Stagnation"
https://doc.rust-lang.org/book/appendix-07-nightly-rust.html
Used for the stability contract that keeps existing Rust code compiling across releases.

Rust release notes, "Version 1.0.0 (2015-05-15)"
https://doc.rust-lang.org/releases.html
Used for the first stable Rust release.

The rustc book, "What is rustc?"
https://doc.rust-lang.org/rustc/what-is-rustc.html
Used for the compiler's role: source code becomes a native binary or library, usually through Cargo.

The Cargo Book, "Why Cargo Exists"
https://doc.rust-lang.org/cargo/guide/why-cargo-exists.html
Used for crates, `rustc`, and why a package manager sits above the compiler.

The Rust Edition Guide, "Introduction"
https://doc.rust-lang.org/edition-guide/introduction.html
Used for editions as the mechanism for otherwise incompatible language changes.

The Standard Library, crate `std`, "The Rust Standard Library"
https://doc.rust-lang.org/std/
Used for the standard library as the portable foundation of Rust programs.

Rust By Example, "Hello World"
https://doc.rust-lang.org/rust-by-example/hello.html
Used as a second official view of the smallest complete program and `rustc`.

crates.io, "The Rust community's crate registry"
https://crates.io/
Used for the public package registry named in the ecosystem overview.

docs.rs
https://docs.rs/
Used for published crate documentation named in the ecosystem overview.

## Books

Programming Rust, 2nd Edition, Chapter 1, "Systems Programmers Can Have Nice Things"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch01.html
Used for the comparison with C and C++, undefined behavior, compile-time safety, and zero-cost abstractions.

Rust in Action, Chapter 1, "Introducing Rust"
https://www.rustinaction.com/
Used for Rust's goals, downsides, and the places where Rust fits best, including command-line tools and data processing.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter when a local toolchain is not yet installed.
