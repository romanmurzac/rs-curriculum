# 00.04 - Implementation

This file is the Implementation step for [00.04 Project structure](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 00.03 before this step.

## Objective and expected behavior

The `rs-runframe` package has a conventional Cargo layout with a library crate and a binary that uses that library. The repository is tagged `v0.4.0`.

## Functional requirements

- Start from tag `v0.3.0`.
- Keep the toolchain pin from 00.02.
- Give the package a library crate and a small binary that uses that library.
- Keep `Cargo.toml` edition and `rust-version` consistent with the pinned stable toolchain.
- Keep tests in the conventional places: a unit test next to library code, and an integration test under `tests/` if the package exposes library behavior.
- Confirm that the package still builds and runs after the layout change.
- Commit the layout and create tag `v0.4.0`.
- Submit `v0.4.0` to the remote.

## Technical constraints

- Place crate roots where Cargo auto-discovers them: `src/lib.rs` and `src/main.rs`.
- Keep one `Cargo.lock` and one `target/` directory.
- Apply layout, crate roots, tests, and the workspace overview from 00.04.

## Quality requirements, tests, and validation

Validate the configured package with:

- `cargo build`
- `cargo run`
- `cargo test`
- `git tag`

## Acceptance criteria

- The package has a library crate and a binary that uses it.
- Edition and `rust-version` are declared.
- `cargo build`, `cargo run`, and `cargo test` succeed.
- Tag `v0.4.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v0.3.0`
- Expected resulting tag: `v0.4.0`

## Restrictions

- The learner chooses library and binary names, module names, and the first public function.
- These instructions state the required result. The learner writes the layout and source files.
- This step ends at the current package layout and tag `v0.4.0`.
