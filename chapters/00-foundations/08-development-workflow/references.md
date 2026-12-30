# 00.08 - References

These sources support the development-workflow lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Hello, Cargo!", sections "Building and Running a Cargo Project" and "Building for Release"
https://doc.rust-lang.org/book/ch01-03-hello-cargo.html
Used for `cargo check` while writing, `cargo build`, `cargo run`, `target/debug`, and `cargo build --release`.

The Cargo Book, "`cargo check`"
https://doc.rust-lang.org/cargo/commands/cargo-check.html
Used for checking a package without final code generation, and for diagnostics that appear only during that later step.

The Cargo Book, "`cargo build`"
https://doc.rust-lang.org/cargo/commands/cargo-build.html
Used for compiling a package and for `cargo build --release`.

The Cargo Book, "`cargo run`", sections "Target Selection" and "Compilation Options"
https://doc.rust-lang.org/cargo/commands/cargo-run.html
Used for running the default binary and for `cargo run --release`.

The Rust Programming Language, Appendix D, "Useful Development Tools", sections "Automatic Formatting with `rustfmt`" and "More Lints with Clippy"
https://doc.rust-lang.org/book/appendix-04-useful-development-tools.html
Used for `cargo fmt`, `cargo clippy`, and the `approx_constant` lint used in the progressive example.

The Rust Style Guide, "Introduction"
https://doc.rust-lang.org/style-guide/
Used for the community style that `rustfmt` applies.

rustfmt, README, sections "Quick start" and "Verifying code is formatted"
https://github.com/rust-lang/rustfmt
Used for `cargo fmt` and for `cargo fmt --check`.

The Cargo Book, "`cargo fmt`"
https://doc.rust-lang.org/cargo/commands/cargo-fmt.html
Used for the Cargo interface to rustfmt as an optional toolchain component.

The Clippy book, "Introduction"
https://doc.rust-lang.org/clippy/
Used for the default `clippy::all` group and its lint levels.

The Clippy book, "Usage", section "Cargo subcommand"
https://doc.rust-lang.org/clippy/usage.html
Used for `cargo clippy` and the default lint set.

The Clippy book, "Clippy's Lints", section "Correctness"
https://doc.rust-lang.org/clippy/lints.html
Used for deny-by-default correctness lints, including the progressive example.

The Cargo Book, "`cargo clippy`"
https://doc.rust-lang.org/cargo/commands/cargo-clippy.html
Used for Clippy as an optional Cargo subcommand.

The rustup book, "Components"
https://rust-lang.github.io/rustup/concepts/components.html
Used for the `rustfmt` and `clippy` components when `cargo fmt` or `cargo clippy` is missing.

The Standard Library, `std::f64::consts::PI`
https://doc.rust-lang.org/std/f64/consts/constant.PI.html
Used as the replacement constant in the progressive example.

The Rust Programming Language, "How to Write Tests"
https://doc.rust-lang.org/book/ch11-01-writing-tests.html
Used for `cargo test`, the generated `it_works` test, and a failing assertion.

The Rust Programming Language, "Controlling How Tests Are Run", section "Running a Subset of Tests by Name"
https://doc.rust-lang.org/book/ch11-02-running-tests.html
Used for filtering `cargo test` by name.

The Rust Programming Language, "Test Organization"
https://doc.rust-lang.org/book/ch11-03-test-organization.html
Used for unit tests, integration tests, doctests, and testing a library through a small binary.

The Cargo Book, "`cargo test`", sections "Documentation tests" and "`--doc`"
https://doc.rust-lang.org/cargo/commands/cargo-test.html
Used for running unit tests, integration tests, and doctests, and for `cargo test --doc`.

The Cargo Book, "Tests"
https://doc.rust-lang.org/cargo/guide/tests.html
Used for `cargo test`, a test-name filter, and documentation tests.

The Cargo Book, "`cargo new`", option "`--lib`"
https://doc.rust-lang.org/cargo/commands/cargo-new.html
Used for creating the library packages in the examples.

The Cargo Book, "`cargo doc`"
https://doc.rust-lang.org/cargo/commands/cargo-doc.html
Used for `target/doc` and `cargo doc --open` when the public API changes.

The rustdoc book, "Documentation tests"
https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html
Used for running documentation examples as tests with `cargo test`.

The Cargo Book, "Profiles", section "Default profiles"
https://doc.rust-lang.org/cargo/reference/profiles.html
Used for the `dev`, `release`, and `test` profiles in the daily loop.

## Books

Programming Rust, 2nd Edition, Chapter 1, "Systems Programmers Can Have Nice Things", section "Writing and Running Unit Tests"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/
Used for `#[test]`, `cargo test`, and a passing unit-test result.

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules", sections "Tests and Documentation", "Integration Tests", and "Doc-Tests"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for `cargo test`, integration tests of a library, and documentation tests.

Rust in Action, Chapter 1, "Introducing Rust", section "Goal of Rust: Productivity"
https://www.rustinaction.com/
Used for Cargo project utilities as part of a repeatable local workflow.

Rust in Action, Chapter 5, "Data in depth", section "Fixed-point number formats"
https://www.rustinaction.com/
Used for running `cargo test` on a library crate and reading a passing or failing result.
