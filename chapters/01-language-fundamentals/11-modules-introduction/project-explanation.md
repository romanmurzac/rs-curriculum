# 01.11 - Explanation

This file is the Explanations step for [01.11 Modules introduction](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Starting tag

The previous project version is [`v1.10.0`](https://github.com/romanmurzac/rs-runframe/tree/v1.10.0).

That tag keeps a small list of names or steps and uses that list while printing startup information.

## What to look at

- The collection from 01.10.
- The print function that still lives in the crate root that defines it.

## Why this shape matters

01.11 moves that function into a module. The crate root then names the behavior through a path instead of defining every item at the top level.
