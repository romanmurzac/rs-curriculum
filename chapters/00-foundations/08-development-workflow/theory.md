# Development workflow

## Introduction

A Rust package is changed, checked, tested, and run with a small set of Cargo commands. Those commands were introduced one at a time in Chapter 00. Daily work uses them as a loop: edit the source, format it, check that it still compiles, lint it, run the tests, and run the program when the change is visible to a user.

This subchapter covers build, check, test, run, format, and lint as a daily loop. Chapter 00.03 introduced `cargo build`, `cargo check`, and `cargo run`. Chapter 00.04 described libraries, binaries, and tests. Chapter 00.05 introduced rustfmt and Clippy. Chapter 00.06 covered debug and release profiles. Chapter 00.07 covered `cargo doc` and doctests. Continuous integration and automated quality gates are taught in Chapter 09.10.

Chapter 00.07 documented a package. This subchapter puts documentation, tests, and the earlier tools into one repeatable local workflow.

## Core theory

### One loop for every Cargo package

Cargo gives every conventional package the same commands. A cloned repository is checked, built, tested, and run without a custom script.

The daily loop uses these commands:

| Command | Role in the loop |
|---|---|
| `cargo fmt` | Rewrite source to the community style |
| `cargo fmt --check` | Report whether the source is already formatted |
| `cargo check` | Check that the package compiles, without producing a final executable |
| `cargo clippy` | Run the default Clippy lints on top of the compiler |
| `cargo test` | Run unit tests, integration tests, and doctests |
| `cargo build` | Produce the debug binary or library artifact |
| `cargo run` | Build and run the default binary |
| `cargo doc --open` | Build and open package documentation |

Each command answers a different question. Format asks whether the source matches rustfmt. Check asks whether the compiler accepts the crate. Clippy asks whether the code has a common mistake or a non-idiomatic shape. Test asks whether the declared behavior still holds. Run asks whether the binary does the visible job.

The loop stays local. The same commands later become the quality gates that CI runs. Chapter 09.10 covers that automation. The fact that matters now is that a change is finished only after the local loop succeeds.

### Format

`cargo fmt` rewrites the package’s Rust files in place. `cargo fmt --check` reports whether the files already match that style and exits with a non-zero status when they do not.

Formatting belongs early in the loop. A formatted tree keeps later diffs small, and `cargo fmt --check` is the same check a reviewer or CI job can repeat.

`cargo fmt` needs parseable source. A file that does not parse is fixed first.

### Check

`cargo check` analyzes the package and its dependencies without the final code-generation step. It is faster than `cargo build` and is the usual command while writing code.

While editing, `cargo check` is the frequent validity check. A type error, an unknown name, or a missing module fails the check. Compiler diagnostics and `rustc --explain` from 00.06 are the response to that failure.

Some diagnostics appear only during code generation. A successful `cargo check` is followed by `cargo build` or `cargo test` when an executable or a complete compile is required.

`cargo check` uses the `dev` profile by default.

### Lint

`cargo clippy` runs Clippy on the package. The default run uses the `clippy::all` group from 00.05.

Clippy needs code that `cargo check` can analyze. A package that does not compile is fixed first. After the compiler accepts the crate, Clippy reports correctness, suspicious, style, complexity, and performance lints.

Correctness lints deny the build. Remaining warnings are cleaned up or allowed by a documented project rule. A local loop that ignores Clippy leaves those reports for later review.

If `cargo clippy` or `cargo fmt` is missing, the `clippy` or `rustfmt` component is added with `rustup component add`, as covered in 00.05.

### Test

`cargo test` compiles and runs the package’s tests. The default run covers:

- unit tests in `src/`, including the `#[cfg(test)]` module that `cargo new --lib` generates
- integration tests in `tests/`
- documentation tests from library documentation comments

A generated library package includes a unit test named `it_works`. That test is a starting point. Writing tests as a discipline belongs later in the curriculum. The workflow fact that matters now is that `cargo test` is the command that runs the tests already present in the package.

`cargo test` uses the `test` profile, which inherits `dev`. The output is grouped by unit tests, then each integration-test crate, then doctests. If a unit test fails, later groups are not run.

`cargo test --doc` runs only the library’s documentation tests. `cargo test` with a filter string runs tests whose names match that string.

A library plus a small binary, from 00.04, is the layout that lets `cargo test` exercise reusable behavior through the public API.

### Build and run

`cargo build` produces artifacts under `target/debug/`. `cargo run` builds with the `dev` profile and runs the default binary. Those commands confirm that the package still produces a runnable program after check, lint, and test have succeeded.

`cargo build --release` and `cargo run --release` use the `release` profile. Daily iteration stays on the default debug build. A release build is used when the change is measured, packaged, or given to a user, as covered in 00.06.

`cargo doc --open` belongs in the loop when a public item or its documentation comments change. 00.07 covered rustdoc and doctests. The workflow fact is that documentation is rebuilt and the doctests are rerun with the rest of `cargo test`.

### A practical sequence

A change has two phases.

While editing:

1. Change the source.
2. Run `cargo check` until the compiler accepts the crate.
3. Run `cargo test` when behavior changes.

Before treating the change as complete:

1. Run `cargo fmt`.
2. Run `cargo clippy`.
3. Run `cargo test`.
4. Run `cargo run` when the package has a binary whose behavior changed.
5. Run `cargo fmt --check` to confirm the tree is formatted.
6. Run `cargo doc --open` when the public API or its comments changed.

The exact order can vary. The requirement is that format, check, lint, test, and run all succeed on the same source.

A failed step stops the loop. The diagnostic, lint, or test failure is fixed, then the loop starts again from the failed step or from `cargo check`.

## Syntax and semantics

The loop operates on one Cargo package, or on a workspace with the same commands. Cargo reads `Cargo.toml`, the lock file, and the conventional source layout. Each command selects a profile and a set of targets, then reports success or failure.

Useful commands:

```console
cargo fmt
cargo fmt --check
cargo check
cargo clippy
cargo test
cargo test --doc
cargo build
cargo run
cargo doc --open
```

`cargo fmt` changes layout. `cargo check` and `cargo clippy` analyze. `cargo test` executes tests. `cargo build` and `cargo run` produce and run the debug binary.

A package that fails `cargo check` is not ready for Clippy, tests, or a meaningful run. A package that fails `cargo test` is not ready to ship even when `cargo build` succeeds.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) runs format, check, and test on a generated library package, then adds a binary and runs it.
- [`02-progressive.md`](examples/02-progressive.md) breaks formatting, a test, and a Clippy lint, then restores the loop.
- [`03-engineering.md`](examples/03-engineering.md) runs the full loop on a library plus binary, including `cargo fmt --check`, Clippy, tests, documentation, and a release run.

Read the theory first, then run each example. Change one line, rerun the loop, and observe which command fails.

## Common mistakes

- **Running only `cargo build`.** A successful build does not format the source, run Clippy, or execute tests.
- **Skipping `cargo check` while editing.** Check is the fast validity command. Build is for producing artifacts.
- **Linting a crate that does not compile.** Clippy needs a crate the compiler can analyze.
- **Treating `cargo test` as optional after a green build.** Tests, including doctests, catch behavior and documentation drift that compilation alone does not.
- **Leaving the tree unformatted.** `cargo fmt` is the style authority. `cargo fmt --check` confirms the result.
- **Using a release build for every edit.** Daily iteration uses the default `dev` profile. Release is for measurement and delivery.
- **Stopping at the first successful command.** The loop is complete when format, check, lint, test, and the needed run all succeed.

## Engineering applications

A local Rust workflow repeats the same loop on every change:

- Format with `cargo fmt` and verify with `cargo fmt --check`.
- Check with `cargo check` while editing.
- Lint with `cargo clippy`.
- Test with `cargo test`.
- Run the binary with `cargo run` when the change is user-visible.
- Rebuild documentation when the public API changes.

`rs-runframe` uses the same loop. Later project work formats, checks, lints, tests, and runs that package with these commands.

## Summary

- Daily Rust work is a loop of format, check, lint, test, and run.
- `cargo check` is the frequent validity check. `cargo build` and `cargo run` produce and execute the debug binary.
- `cargo clippy` runs after the crate compiles. `cargo test` runs unit tests, integration tests, and doctests.
- `cargo fmt` applies the community style. `cargo fmt --check` verifies it.
- A change is complete when that loop succeeds on the same source.
