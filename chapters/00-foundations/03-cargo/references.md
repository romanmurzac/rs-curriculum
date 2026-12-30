# 00.03 - References

These sources support the Cargo lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Cargo Book, "Why Cargo Exists"
https://doc.rust-lang.org/cargo/guide/why-cargo-exists.html
Used for Cargo versus `rustc`, packages, and repeatable builds.

The Cargo Book, "Creating a New Package"
https://doc.rust-lang.org/cargo/guide/creating-a-new-project.html
Used for `cargo new`, the generated manifest, `cargo build`, `cargo run`, and `Cargo.lock`.

The Cargo Book, Appendix, "Glossary", entries "Package" and "Crate"
https://doc.rust-lang.org/cargo/appendix/glossary.html
Used for the distinction between a package and a crate.

The Cargo Book, "The Manifest Format"
https://doc.rust-lang.org/cargo/reference/manifest.html
Used for `Cargo.toml` package metadata and the `[dependencies]` table.

The Cargo Book, "Dependencies"
https://doc.rust-lang.org/cargo/guide/dependencies.html
Used for adding a crates.io dependency and for transitive dependencies.

The Cargo Book, "Specifying Dependencies", section "Default requirements"
https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html
Used for caret version requirements such as `"0.10.1"` and `"1.2.3"`.

The Cargo Book, "`cargo add`"
https://doc.rust-lang.org/cargo/commands/cargo-add.html
Used for adding a registry dependency from the command line.

The Cargo Book, "Cargo.toml vs Cargo.lock"
https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html
Used for version requirements versus exact locked versions, and for `cargo update`.

The Cargo Book, FAQ, "Why have Cargo.lock in version control?"
https://doc.rust-lang.org/cargo/faq.html#why-have-cargolock-in-version-control
Used for committing the lock file and for the fact that consumers still follow `Cargo.toml`.

The Cargo Book, "Publishing on crates.io"
https://doc.rust-lang.org/cargo/reference/publishing.html
Used for the short publishing introduction in this subchapter. The full workflow is taught in Chapter 09.16.

The Rust Programming Language, "Hello, Cargo!"
https://doc.rust-lang.org/book/ch01-03-hello-cargo.html
Used for creating, checking, building, and running a Cargo package.

The Rust Programming Language, "Programming a Guessing Game", section "Generating a Secret Number"
https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html
Used for adding the `rand` crate, caret requirements, transitive dependencies, and `Cargo.lock`.

crates.io, crate `rand`
https://crates.io/crates/rand
Used as a consumer view of a published crate: name, version, license, and docs.rs link.

docs.rs, crate `rand`
https://docs.rs/rand/latest/rand/
Used for published crate documentation after a crate is available on crates.io.

## Books

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for crates, crates.io dependencies, transitive dependencies, and `Cargo.lock`.

Rust in Action, Chapter 2, "Language foundations", section "Including third-party code"
https://www.rustinaction.com/
Used for adding a crates.io dependency with Cargo and observing the resulting build.
