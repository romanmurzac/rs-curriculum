# 00.06 - Explanation

This file is the Explanations step for [00.06 Compilation](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v0.5.0`](https://github.com/romanmurzac/rs-runframe/tree/v0.5.0).

That tag keeps the library and binary layout and adds the rustfmt and Clippy setup. `cargo fmt --check` and `cargo clippy` are part of the project.

## What to look at

- Any rustfmt or Clippy configuration recorded in 00.05.
- The identity files that describe the formatting and linting setup.
- The current crate roots that those tools format and lint.

## Why this shape matters

00.06 compiles the same package. A formatted, lint-clean tree is the input to `cargo check`, `cargo build`, and the release profile.
