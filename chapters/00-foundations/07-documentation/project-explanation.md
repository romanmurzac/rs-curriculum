# 00.07 - Explanation

This file is the Explanations step for [00.07 Documentation](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v0.6.0`](https://github.com/romanmurzac/rs-runframe/tree/v0.6.0).

That tag keeps the tooling setup and records debug and release compilation. The current package checks, builds, and produces a release artifact.

## What to look at

- The recorded debug and release compilation commands.
- The library crate that those commands compile.
- Any public item the binary currently calls.

## Why this shape matters

00.07 documents the compiled library. rustdoc reads the crate that 00.06 already builds.
