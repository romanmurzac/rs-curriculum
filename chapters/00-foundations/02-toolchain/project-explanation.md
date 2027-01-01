# 00.02 - Explanation

This file is the Explanations step for [00.02 Toolchain](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v0.1.0`](https://github.com/romanmurzac/rs-runframe/tree/v0.1.0).

That tag records the named `rs-runframe` repository. It contains project identity files such as `README.md`. It does not yet contain a Cargo package or a toolchain pin.

## What to look at

- The repository exists and names the project.
- Git history starts here as the first curriculum tag.
- No `Cargo.toml` or `src/` tree is required yet.

## Why this shape matters

00.02 installs the compiler that later steps will use, then pins that toolchain in the same repository. The pin belongs in the project so a later checkout uses the same stable channel.
