# 00.04 - Explanation

This file is the Explanations step for [00.04 Project structure](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v0.3.0`](https://github.com/romanmurzac/rs-runframe/tree/v0.3.0).

That tag is a small runnable Cargo package. Cargo can build and run its binary. The package still uses the first layout produced by initialization.

## What to look at

- `Cargo.toml` and `Cargo.lock`.
- The crate root that `cargo run` starts.
- The toolchain pin from 00.02.

## Why this shape matters

00.04 gives the package a library and a binary. Later chapters can add behavior to the library while `main` stays small.
