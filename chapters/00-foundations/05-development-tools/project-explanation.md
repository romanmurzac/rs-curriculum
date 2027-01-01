# 00.05 - Explanation

This file is the Explanations step for [00.05 Development tools](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v0.4.0`](https://github.com/romanmurzac/rs-runframe/tree/v0.4.0).

That tag is a Cargo package with a library crate and a binary that uses it. Edition and `rust-version` are declared. The toolchain pin remains in place.

## What to look at

- `src/lib.rs` as the library crate root.
- `src/main.rs` as the binary crate root.
- The tests that 00.04 asked for.

## Why this shape matters

00.05 runs rustfmt and Clippy against that layout. Formatting and linting become part of the repository, not a private editor habit.
