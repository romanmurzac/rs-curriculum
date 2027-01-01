# 00.03 - Implementation

This file is the Implementation step for [00.03 Cargo](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 00.02 before this step.

## Objective and expected behavior

`rs-runframe` becomes a small runnable Cargo package. Cargo can build and run a binary. The repository is tagged `v0.3.0`.

## Functional requirements

- Start from tag `v0.2.0`.
- Keep the existing `README.md`, `LICENSE`, `.gitignore`, and `rust-toolchain.toml`.
- Initialize a Cargo package that produces a binary Cargo can run.
- Use Cargo to create or initialize that package.
- Commit `Cargo.lock` with the package.
- Confirm that `cargo build` and `cargo run` succeed.
- Commit the package and create tag `v0.3.0`.
- Submit `v0.3.0` to the remote.
- Keep the baseline to one runnable package.

## Technical constraints

- Use Cargo as the project build entry point.
- Keep package metadata in `Cargo.toml`.
- Use a current stable edition. `cargo new` currently writes `edition = "2024"`.
- Apply packages, crates, manifests, lock files, `cargo build`, and `cargo run` from 00.03.
- Keep source under the conventional Cargo layout.

## Quality requirements, tests, and validation

Validate the initialized package with:

- `cargo build`
- `cargo run`
- `git tag`

The run starts the package binary and exits successfully.

## Acceptance criteria

- The repository contains a runnable Cargo package.
- `cargo build` and `cargo run` succeed.
- `Cargo.lock` is present.
- The toolchain pin from 00.02 remains.
- Tag `v0.3.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v0.2.0`
- Expected resulting tag: `v0.3.0`

## Restrictions

- The learner chooses package names and the first binary message.
- These instructions state the required result. The learner writes `Cargo.toml` and the source files.
- This step ends at one runnable package and tag `v0.3.0`.
