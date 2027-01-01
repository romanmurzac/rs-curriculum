# Development workflow

## Introduction

A Rust package is changed, checked, tested, and run with a small set of Cargo commands. Those commands were introduced one at a time in Chapter 00. Daily work uses them as a loop: edit the source, format it, check that it still compiles, lint it, run the tests, and run the program when the change is visible to a user.

This subchapter covers build, check, test, run, format, and lint as a daily loop. Chapter 00.03 introduced `cargo build`, `cargo check`, and `cargo run`. Chapter 00.04 described libraries, binaries, and tests. Chapter 00.05 introduced rustfmt and Clippy. Chapter 00.06 covered debug and release profiles. Chapter 00.07 covered `cargo doc` and doctests. Continuous integration and automated quality gates are taught in Chapter 09.10.

Chapter 00.07 documented a package. This subchapter puts documentation, tests, and the earlier tools into one repeatable local workflow.

## Core theory

### One loop for every Cargo package

A daily loop is a fixed sequence of local checks that a change must pass before the learner treats that change as complete. Cargo gives every conventional package the same commands, so the loop is the same in a generated scratch package and in an unfamiliar repository. A cloned package is checked, built, tested, and run without a custom script.

The toolchain needs this loop because each earlier command answers only one question. A successful `cargo build` can still leave unformatted source, a Clippy lint, a failing test, or outdated documentation. Running the commands as a loop makes those remaining questions visible before the change is shared.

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

Each command answers a different question. Format asks whether the source matches rustfmt. Check asks whether the compiler accepts the crate. Clippy asks whether the code has a common mistake or a non-idiomatic shape. Test asks whether the declared behavior still holds. Run asks whether the binary does the visible job. Documentation asks whether the public API still renders and whether its examples still run.

A small package uses the loop by running these commands after an edit. Each command checks its own rule and exits with a success or failure status. When a step fails, the loop stops at that diagnostic, lint, or test. The learner fixes the source, then starts again from the failed step or from `cargo check`.

The loop stays local. The same commands later become the quality gates that CI runs. Chapter 09.10 covers that automation. The fact that matters now is that a change is finished only after the local loop succeeds.

### Format

`cargo fmt` rewrites the package’s Rust files in place. `cargo fmt --check` reports whether the files already match that style and exits with a non-zero status when they still need rewriting. 00.05 taught rustfmt as the style authority. In the daily loop, format is the first shared check, because later diffs stay small when the tree already matches the community style.

Formatting belongs early in the loop. A formatted tree keeps later diffs small, and `cargo fmt --check` is the same check a reviewer or CI job can repeat. After an edit, `cargo fmt` rewrites indentation and wrapping. `cargo fmt --check` then succeeds. Leaving the tree unformatted makes the next review start with layout noise, and `--check` fails until the formatter runs.

`cargo fmt` needs parseable source. A file that fails to parse is fixed first. rustfmt then has valid Rust to rewrite. A syntax error produces a parse failure from the formatter and from the compiler, so the loop cannot treat formatting as done.

A small loop step looks like this. After `cargo new --lib`, the generated `src/lib.rs` already matches the community style, so `cargo fmt --check` succeeds. If a learner writes `pub fn add(left:u64,right:u64)->u64{`, `cargo fmt --check` reports that `src/lib.rs` is unformatted and exits with a non-zero status. `cargo fmt` rewrites the file. The second `--check` then succeeds, and the function still returns the same sum. Formatting therefore changes layout. The compiler’s later validity check is a separate question, which is why format sits at the front of the loop and check still has to run.

### Check

`cargo check` analyzes the package and its dependencies without the final code-generation step. It is faster than `cargo build` and is the usual command while writing code. 00.06 taught check as the fast validity check. In the daily loop, check is the command that answers whether the current edit still compiles.

While editing, `cargo check` is the frequent validity check. A type error, an unknown name, or a missing module fails the check. Compiler diagnostics and `rustc --explain` from 00.06 are the response to that failure. The first diagnostic’s message and source span are the starting point. Later errors often follow from the first one.

Some diagnostics appear only during code generation. A successful `cargo check` is followed by `cargo build` or `cargo test` when an executable or a complete compile is required. Treating a green check as the last compile before shipping leaves the final artifact unproduced.

`cargo check` uses the `dev` profile by default. Daily iteration therefore stays on the development profile from 00.06 unless a later step asks for a release artifact.

A small check step uses the package Cargo already knows. `cargo check` reads `Cargo.toml`, compiles each crate far enough to apply the language rules, and reports success when every selected crate is accepted. A print of `{count}` with no `count` binding fails that check with `E0425`, the diagnostic taught in 00.06. The loop then stops. Clippy, tests, and `cargo run` wait until the compiler accepts the crate. After the binding is added, `cargo check` succeeds, and the later loop commands have a valid program to inspect.

Check is a frequent command because it answers the validity question quickly. Build is the command that writes the artifact. The loop uses both: check while the edit is still changing, then build when the package must produce a binary.

### Lint

`cargo clippy` runs Clippy on the package. The default run uses the `clippy::all` group from 00.05. Clippy sits after the compiler in the loop because it needs a crate `rustc` can already analyze. A package that fails `cargo check` is not ready for a useful lint pass.

Clippy needs code that `cargo check` can analyze. A package that does not compile is fixed first. After the compiler accepts the crate, Clippy reports correctness, suspicious, style, complexity, and performance lints. Correctness lints deny the build. Remaining warnings are cleaned up or allowed by a documented project rule. A local loop that ignores Clippy leaves those reports for later review.

The progressive example in this subchapter compiles a function that uses `3.1415`, then fails `cargo clippy` with `clippy::approx_constant`. Replacing that value with `std::f64::consts::PI` restores the lint step. `cargo check` had already accepted the crate, which is why lint is a separate question from compilation.

If `cargo clippy` or `cargo fmt` is missing, the `clippy` or `rustfmt` component is added with `rustup component add`, as covered in 00.05. The loop then continues on the same package.

Clippy checks the default groups from 00.05: `clippy::correctness` denies, and `clippy::suspicious`, `clippy::style`, `clippy::complexity`, and `clippy::perf` warn. A correctness hit fails `cargo clippy` even after `cargo check` succeeded. A remaining warning is still a loop result. The learner either rewrites the code or records a documented allow. Skipping Clippy after a green check leaves those reports for a later review, which is why lint is a required loop step.

### Test

`cargo test` compiles and runs the package’s tests. The default run covers:

- unit tests in `src/`, including the `#[cfg(test)]` module that `cargo new --lib` generates
- integration tests in `tests/`
- documentation tests from library documentation comments

A generated library package includes a unit test named `it_works`. That test is a starting point. Writing tests as a discipline belongs later in the curriculum. The workflow fact that matters now is that `cargo test` is the command that runs the tests already present in the package. A successful `cargo build` can still hide a failing assertion. The loop therefore runs tests after the crate compiles.

`cargo test` uses the `test` profile, which inherits `dev`. The output is grouped by unit tests, then each integration-test crate, then doctests. If a unit test fails, later groups are not run. The progressive example changes `assert_eq!(result, 4);` to `assert_eq!(result, 5);`. `tests::it_works` then fails because `add(2, 2)` equals `4`. Restoring the assertion lets the later groups run.

`cargo test --doc` runs only the library’s documentation tests. `cargo test` with a filter string runs tests whose names match that string. A filter is useful when one test is under repair. The full `cargo test` remains the loop command that checks every group.

A library plus a small binary, from 00.04, is the layout that lets `cargo test` exercise reusable behavior through the public API. Integration tests call the library. Doctests from 00.07 call the same public API. A package that keeps important logic only in `src/main.rs` gives `tests/` little public surface to exercise.

The minimal example in this subchapter runs the generated `it_works` test and reports `0` documentation tests when the library has no fenced examples yet. The engineering example later adds a unit test, an integration test, and a doctest, and `cargo test` runs all three groups.

`cargo test` checks two things at once: the test crates compile, and each test function or doctest passes. A test that fails to compile is a compiler failure inside the test build. A test that compiles and then fails an assertion is a behavior failure. Both stop the loop. `cargo build` can still succeed in the second case, because the ordinary binary build omits `#[cfg(test)]` code. That is why a green build is an incomplete loop result. The test command is the check that the declared behavior still holds.

A failing doctest, taught in 00.07, also fails `cargo test`. The example in a `///` comment is part of the package’s declared behavior once it is a fenced Rust block. The loop therefore treats documentation examples as tests, and a public API change is unfinished until those examples pass again.

### Build and run

`cargo build` produces artifacts under `target/debug/`. `cargo run` builds with the `dev` profile and runs the default binary. Those commands confirm that the package still produces a runnable program after check, lint, and test have succeeded. Build writes the artifact. Run executes it. A library-only package can finish the loop at test, because there is no default binary to run.

`cargo build --release` and `cargo run --release` use the `release` profile. Daily iteration stays on the default debug build. A release build is used when the change is measured, packaged, or given to a user, as covered in 00.06. Using a release build for every edit spends extra compile time and drops the debug information a debugger from 00.05 expects.

`cargo doc --open` belongs in the loop when a public item or its documentation comments change. 00.07 covered rustdoc and doctests. The workflow fact is that documentation is rebuilt and the doctests are rerun with the rest of `cargo test`. Opening the HTML confirms that the crate page and item pages still show the intended summaries. A public API change that skips this rebuild can leave `target/doc` describing the previous comments.

Build and run check a different question from tests. Tests ask whether declared assertions hold. Run asks whether the default binary starts and produces the visible result. The minimal example in this subchapter adds `src/main.rs` to a library package, then uses `cargo run` to print `4`. `cargo build` writes the same debug binary under `target/debug/` and leaves it unexecuted. A package whose tests pass and whose binary still prints the wrong value therefore fails the run step. When the change is user-visible, the loop includes that run.

A library-only package has no default binary. `cargo run` then reports that a binary target is required. The loop for that package stops at the checks that still apply: format, check, lint, test, and documentation. Adding a binary later brings `cargo run` back into the required set.

### A practical sequence

A change has two phases. The first phase keeps the compiler and the tests close to the edit. The second phase treats the tree as a candidate for a finished change.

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

The exact order can vary. The requirement is that format, check, lint, test, and run all succeed on the same source. A failed step stops the loop. The diagnostic, lint, or test failure is fixed, then the loop starts again from the failed step or from `cargo check`. Stopping at the first successful command leaves later questions unasked: a formatted tree can still fail Clippy, and a green build can still fail a test.

The engineering example in this subchapter runs the full loop on a library plus binary, including `cargo fmt --check`, Clippy, tests, documentation, and a later `cargo run --release`. Daily iteration in that example stays on the default debug commands.

## Syntax and semantics

The loop operates on one Cargo package, or on a workspace with the same commands. Cargo reads `Cargo.toml`, the lock file, and the conventional source layout. Each command selects a profile and a set of targets, then reports success or failure.

The package from 00.04 is the input: crate roots under `src/`, unit tests beside the library, integration tests in `tests/`, and documentation comments on the public API. A missing binary makes `cargo run` fail because there is no default executable. A library-only loop therefore stops after the checks that still apply.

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

A package that fails `cargo check` is not ready for Clippy, tests, or a meaningful run. A package that fails `cargo test` is not ready to ship even when `cargo build` succeeds. A package that fails `cargo fmt --check` still compiles, and the loop still treats formatting as unfinished. A package that fails `cargo clippy` still compiles, and the loop still treats the lint as unfinished.

A complete successful pass reports a formatted tree, a compiling crate, no default Clippy lints, passing unit tests, integration tests, and doctests, a debug binary when the package has one, and rebuilt documentation when the public API changed.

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

`rs-runframe` uses the same loop. This subchapter validates the daily loop and tags `v0.8.0`. The validated commands are format, check, Clippy, test, build, run, and a documentation rebuild on the package that already has rustfmt and Clippy from 00.05, debug and release builds from 00.06, and crate-level documentation from 00.07. `v0.8.0` is the Chapter 01 starting point.

## Summary

- Daily Rust work is a loop of format, check, lint, test, and run.
- `cargo check` is the frequent validity check. `cargo build` and `cargo run` produce and execute the debug binary.
- `cargo clippy` runs after the crate compiles. `cargo test` runs unit tests, integration tests, and doctests.
- `cargo fmt` applies the community style. `cargo fmt --check` verifies it.
- `cargo doc --open` rebuilds and opens package documentation when a public item or its comments change.
- A change is complete when that loop succeeds on the same source.
