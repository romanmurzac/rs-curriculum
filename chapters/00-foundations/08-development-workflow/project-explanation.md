# 00.08 - Explanation

This file is the Explanations step for [00.08 Development workflow](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v0.7.0`](https://github.com/romanmurzac/rs-runframe/tree/v0.7.0).

That tag is the initialized package with crate-level documentation. `cargo doc` builds the library documentation.

## What to look at

- Crate-level `//!` comments on the library crate.
- `///` comments on the public item the binary uses.
- The compile, format, and lint setup from 00.05 and 00.06.

## Why this shape matters

00.08 runs the full daily loop against that package and records `v0.8.0` as the Chapter 01 starting point.
