# 00.06 - References

These sources support the compilation lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Hello, World!", section "Compilation and Execution"
https://doc.rust-lang.org/book/ch01-02-hello-world.html
Used for ahead-of-time compilation with `rustc`, the native executable, and the Windows `.exe` and `.pdb` files.

The Rust Programming Language, "Hello, Cargo!", sections "Building and Running a Cargo Project" and "Building for Release"
https://doc.rust-lang.org/book/ch01-03-hello-cargo.html
Used for `cargo check`, `cargo build`, `cargo run`, `target/debug`, `cargo build --release`, and `target/release`.

The rustc book, "What is rustc?", section "Basic usage"
https://doc.rust-lang.org/rustc/what-is-rustc.html
Used for `rustc` as the compiler, `cargo build --verbose`, and the crate as the compilation unit.

The Cargo Book, "`cargo check`"
https://doc.rust-lang.org/cargo/commands/cargo-check.html
Used for checking a package without final code generation, and for diagnostics that appear only during that later step.

The Cargo Book, "`cargo build`"
https://doc.rust-lang.org/cargo/commands/cargo-build.html
Used for compiling a package, `--release`, `--verbose`, and `--profile`.

The Cargo Book, "`cargo run`", section "Compilation Options"
https://doc.rust-lang.org/cargo/commands/cargo-run.html
Used for running the debug binary and for `cargo run --release`.

The Cargo Book, "Build cache"
https://doc.rust-lang.org/cargo/guide/build-cache.html
Used for `target/debug/`, `target/release/`, named profile directories, and incremental compiler output.

The Rust Programming Language, "Programming a Guessing Game", section "Comparing the Guess to the Secret Number"
https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html
Used for reading a compiler diagnostic, the error code, the source span, and `rustc --explain`.

The rustc book, "Command-line arguments", section "`--explain`"
https://doc.rust-lang.org/rustc/command-line-arguments.html
Used for printing the extended explanation of a compiler error code.

rustc error codes
https://doc.rust-lang.org/error_codes/error-index.html
Used as the index of compiler error codes that `rustc --explain` can open.

rustc error codes, "E0425"
https://doc.rust-lang.org/error_codes/E0425.html
Used for the unresolved-name error in the progressive example.

The rustc book, "Lints"
https://doc.rust-lang.org/rustc/lints/index.html
Used for compiler lints, warnings versus errors, and unused-variable reports.

The rustc book, "Lint Levels"
https://doc.rust-lang.org/rustc/lints/levels.html
Used for `allow`, `warn`, `deny`, and `forbid`, command-line lint flags, crate attributes, and `--cap-lints` on dependencies.

The rustc book, "Warn-by-default Lints", "`unused_variables`"
https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html
Used for the unused-variable warning in the progressive example.

The Cargo Book, "`cargo rustc`"
https://doc.rust-lang.org/cargo/commands/cargo-rustc.html
Used for passing extra compiler flags to the final `rustc` invocation, and for `RUSTFLAGS`.

The Cargo Book, "Environment Variables", "`RUSTFLAGS`"
https://doc.rust-lang.org/cargo/reference/environment-variables.html
Used for flags passed to every compiler invocation Cargo starts.

The Cargo Book, "Profiles", sections "Profile settings" and "Default profiles"
https://doc.rust-lang.org/cargo/reference/profiles.html
Used for `dev`, `release`, `test`, and `bench`; `opt-level`, `debug`, `overflow-checks`, and `debug-assertions`; and workspace-root profile tables.

The Rust Programming Language, "Customizing Builds with Release Profiles"
https://doc.rust-lang.org/book/ch14-01-release-profiles.html
Used for the `dev` and `release` profiles, `Finished` profile output, and `[profile.*]` overrides.

The Rust Programming Language, "Data Types", section "Integer Overflow"
https://doc.rust-lang.org/book/ch03-02-data-types.html
Used for debug-mode overflow panics, release-mode wrapping, and the engineering example.

The rustc book, "Codegen options", sections "`opt-level`", "`debuginfo`", "`debug-assertions`", and "`overflow-checks`"
https://doc.rust-lang.org/rustc/codegen-options/index.html
Used for the compiler flags behind Cargo profile settings.

## Books

Programming Rust, 2nd Edition, Chapter 3, "Fundamental Types", section "Checked, Wrapping, Saturating, and Overflowing Arithmetic"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/
Used for debug-build overflow panics and release-build wrapping.

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules", sections "Crates" and "Build Profiles"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for one `rustc` invocation per crate, `cargo build --release`, skipped overflow checks, skipped `debug_assert!`, and `[profile.release]`.

Rust in Action, Chapter 1, "Introducing Rust", sections "What does Rust look and feel like?" and "Goal of Rust: Safety"
https://www.rustinaction.com/
Used for `cargo run --release`, `cfg!(debug_assertions)`, and debug-mode integer overflow.

Rust in Action, Chapter 2, "Language foundations", sections "Compiling single files with rustc" and "Compiling Rust projects with cargo"
https://www.rustinaction.com/
Used for compiling with `rustc`, running a Cargo debug build, and inspecting the `rustc` invocation with verbose Cargo output.
