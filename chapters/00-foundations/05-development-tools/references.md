# 00.05 - References

These sources support the development-tools lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, Appendix D, "Useful Development Tools"
https://doc.rust-lang.org/book/appendix-04-useful-development-tools.html
Used for `cargo fmt`, `cargo fix`, `cargo clippy`, and rust-analyzer.

The Rust Programming Language, "Installation", section "Reading the Local Documentation"
https://doc.rust-lang.org/book/ch01-01-installation.html
Used for `rustup doc` and the local copy of the official documentation.

The Rust Style Guide, "Introduction"
https://doc.rust-lang.org/style-guide/
Used for the community style that `rustfmt` applies.

rustfmt, README, sections "Quick start", "Verifying code is formatted", and "Configuring Rustfmt"
https://github.com/rust-lang/rustfmt
Used for `cargo fmt`, `--check`, and `rustfmt.toml`.

The Cargo Book, "`cargo fmt`"
https://doc.rust-lang.org/cargo/commands/cargo-fmt.html
Used for the Cargo interface to rustfmt as an optional toolchain component.

The Clippy book, "Introduction"
https://doc.rust-lang.org/clippy/
Used for Clippy lint groups and their default levels.

The Clippy book, "Usage"
https://doc.rust-lang.org/clippy/usage.html
Used for `cargo clippy`, lint configuration, `cargo clippy --fix`, and the `pedantic` and `restriction` groups.

The Clippy book, "Clippy's Lints"
https://doc.rust-lang.org/clippy/lints.html
Used for what each lint group reports and when a lint is fixed or allowed.

The Clippy book, "Installation"
https://doc.rust-lang.org/clippy/installation.html
Used for adding the `clippy` component when it is missing from a toolchain.

The Cargo Book, "`cargo clippy`"
https://doc.rust-lang.org/cargo/commands/cargo-clippy.html
Used for Clippy as an optional Cargo subcommand.

The Cargo Book, "`cargo fix`"
https://doc.rust-lang.org/cargo/commands/cargo-fix.html
Used for applying rustc suggestions, `--allow-no-vcs`, and edition migration with `--edition`.

The rustup book, "Components"
https://rust-lang.github.io/rustup/concepts/components.html
Used for `rustfmt`, `clippy`, `rust-docs`, `rust-analyzer`, and `rust-src`.

The rustup book, "Proxies"
https://rust-lang.github.io/rustup/concepts/proxies.html
Used for `rust-analyzer`, `cargo-clippy`, `rust-lldb`, and `rust-gdb`.

The Cargo Book, "`cargo doc`"
https://doc.rust-lang.org/cargo/commands/cargo-doc.html
Used for building package documentation under `target/doc` and for `--open`.

The Standard Library, `std::f64::consts::PI`
https://doc.rust-lang.org/std/f64/consts/constant.PI.html
Used as the local-documentation lookup in the progressive example.

The rustc book, "Command-line arguments", section "`--explain`"
https://doc.rust-lang.org/rustc/command-line-arguments.html
Used for printing the extended explanation of a compiler error code.

rustc error codes
https://doc.rust-lang.org/error_codes/error-index.html
Used as the index of compiler error codes that `rustc --explain` can open.

Rust Documentation
https://doc.rust-lang.org/stable/
Used for the local documentation set opened by `rustup doc`, including toolchain books and package docs.

## Ecosystem documentation

rust-analyzer, "Introduction"
https://rust-analyzer.github.io/book/
Used for language-server features, rustfmt integration, and rustc and Clippy diagnostics.

rust-analyzer, "Installation"
https://rust-analyzer.github.io/book/installation.html
Used for the language-server binary, LSP editor support, and `rust-src`.

rust-analyzer, "VS Code"
https://rust-analyzer.github.io/book/vs_code.html
Used for the Visual Studio Code extension that bundles the rust-analyzer binary.

## Books

Programming Rust, 2nd Edition, Chapter 1, "Systems Programmers Can Have Nice Things", section "rustup and Cargo"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/
Used for `rustup doc --std` and the locally installed standard-library documentation.

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules", section "Documentation"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for `cargo doc --open` and generated HTML under `target/doc`.

Rust in Action, Chapter 2, "Language foundations", section "Generating crates' documentation locally"
https://www.rustinaction.com/
Used for building local package and dependency documentation with `cargo doc`.
