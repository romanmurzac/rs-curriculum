# 01.12 - Explanation

This file is the Explanations step for [01.12 Crate and module decomposition](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v1.11.0`](https://github.com/romanmurzac/rs-runframe/tree/v1.11.0).

That tag moves the print function into a module and calls it through a module path.

## What to look at

- The module from 01.11.
- The path used to call the print function.
- The crate root that currently still holds other startup items.

## Why this shape matters

01.12 splits remaining startup, naming, and reporting work by responsibility. The binary then uses a small set of module paths instead of one growing crate root.
