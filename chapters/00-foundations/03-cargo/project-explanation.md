# 00.03 - Explanation

This file is the Explanations step for [00.03 Cargo](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v0.2.0`](https://github.com/romanmurzac/rs-runframe/tree/v0.2.0).

That tag keeps the named repository from 00.01 and adds `rust-toolchain.toml`. The pin records the stable channel and the rustfmt and Clippy components. The repository still has no Cargo package.

## What to look at

- `rust-toolchain.toml` at the repository root.
- `rustup show` from that root, which should report the pinned toolchain.
- The absence of `Cargo.toml` and `src/`.

## Why this shape matters

00.03 adds the first Cargo package on top of a pinned toolchain. Cargo then becomes the build entry point for every later project step.
