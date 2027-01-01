# 01.01 - Explanation

This file is the Explanations step for [01.01 Language syntax](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v0.8.0`](https://github.com/romanmurzac/rs-runframe/tree/v0.8.0).

That tag is the initialized runnable package from Chapter 00: toolchain pin, Cargo package, library and binary layout, rustfmt and Clippy, compilation, crate documentation, and the daily loop.

## What to look at

- `src/main.rs` as the binary crate root.
- `src/lib.rs` as the library crate root.
- The public library item the binary already uses.

## Why this shape matters

01.01 uses that binary as the first language step. A print of the application name is a small program with statements, a macro call, and a crate that Cargo already runs.
