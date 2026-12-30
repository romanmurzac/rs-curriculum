# 00.02 - References

These sources support the toolchain lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The rustup book, "Concepts"
https://rust-lang.github.io/rustup/concepts/index.html
Used for toolchains, channels, targets, components, profiles, and the proxy model.

The rustup book, "Installation"
https://rust-lang.github.io/rustup/installation/index.html
Used for the Cargo `bin` directory, `PATH`, and checking `rustc --version` after install.

The rustup book, "Windows"
https://rust-lang.github.io/rustup/installation/windows.html
Used for the default MSVC host and the MSVC and GNU Windows ABIs.

The rustup book, "MSVC prerequisites"
https://rust-lang.github.io/rustup/installation/windows-msvc.html
Used for the linker, libraries, and Windows SDK required to produce an `.exe` on MSVC targets.

The rustup book, "Basic usage", section "Keeping Rust up to date"
https://rust-lang.github.io/rustup/basics.html
Used for `rustup update` and `rustup self update`.

The rustup book, "Channels"
https://rust-lang.github.io/rustup/concepts/channels.html
Used for stable, beta, nightly, versioned toolchains, and dated nightlies.

The rustup book, "Toolchains", section "Toolchain specification"
https://rust-lang.github.io/rustup/concepts/toolchains.html
Used for toolchain names such as `stable`, `1.85.0`, and host-qualified names.

The rustup book, "Components"
https://rust-lang.github.io/rustup/concepts/components.html
Used for required and optional toolchain components, including rustfmt, Clippy, rust-docs, and rust-analyzer.

The rustup book, "Profiles"
https://rust-lang.github.io/rustup/concepts/profiles.html
Used for the `minimal`, `default`, and `complete` install profiles.

The rustup book, "Overrides", section "The toolchain file"
https://rust-lang.github.io/rustup/overrides.html
Used for toolchain selection order and `rust-toolchain.toml`.

The rustup book, "Cross-compilation"
https://rust-lang.github.io/rustup/cross-compilation.html
Used for host versus target and for `rustup target add`.

The Rust Programming Language, "Installation"
https://doc.rust-lang.org/book/ch01-01-installation.html
Used for the recommended install path, Windows linker requirements, updates, and uninstalling.

The Rust Programming Language, Appendix G, "How Rust is Made and “Nightly Rust”", section "Choo, Choo! Release Channels and Riding the Trains"
https://doc.rust-lang.org/book/appendix-07-nightly-rust.html
Used for the six-week release train and the stable, beta, and nightly channels.

The Rust Edition Guide, "What are Editions?"
https://doc.rust-lang.org/edition-guide/editions/index.html
Used for editions as opt-in language revisions that keep crates interoperable.

The Rust Edition Guide, "Creating a new project"
https://doc.rust-lang.org/edition-guide/editions/creating-a-new-project.html
Used for the current default edition written by `cargo new`.

The Rust Edition Guide, "Rust 2024"
https://doc.rust-lang.org/edition-guide/rust-2024/index.html
Used for the compiler version that stabilized edition 2024.

The Cargo Book, "The Manifest Format", section "The `edition` field"
https://doc.rust-lang.org/cargo/reference/manifest.html#the-edition-field
Used for the package edition key and the 2015 fallback when the key is omitted.

The Cargo Book, "Rust Version"
https://doc.rust-lang.org/cargo/reference/rust-version.html
Used for `rust-version`, MSRV diagnostics, and `--ignore-rust-version`.

## Books

Programming Rust, 2nd Edition, Chapter 2, "A Tour of Rust", section "rustup and Cargo"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch02.html
Used for installing Rust with rustup and checking `cargo`, `rustc`, and `rustdoc`.

Rust in Action, Chapter 1, "Introducing Rust", section "Installing Rust"
https://www.rustinaction.com/
Used as a second account of installing Rust with the official rustup installer.
