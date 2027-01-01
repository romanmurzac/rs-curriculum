# 00.08 - Implementation

This file is the Implementation step for [00.08 Development workflow](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 00.07 before this step.

## Objective and expected behavior

The configured `rs-runframe` package passes the local daily loop and is recorded as `v0.8.0`.

## Functional requirements

- Start from tag `v0.7.0`.
- Format the package with `cargo fmt`.
- Confirm formatting with `cargo fmt --check`.
- Check the package with `cargo check`.
- Lint the package with `cargo clippy`.
- Run the package tests with `cargo test`.
- Build and run the default binary with `cargo run`.
- Build package documentation with `cargo doc`.
- Commit any remaining daily-loop cleanup.
- Create the tag `v0.8.0` on that commit.
- Submit `v0.8.0` to the remote.

## Technical constraints

- Use the daily loop from 00.08.
- Use rustfmt and Clippy from the pinned toolchain.
- Use the `dev` profile for the daily loop. A release build remains available from 00.06.
- Keep the repository a clean engineering codebase.

## Quality requirements, tests, and validation

Validate the baseline with:

- `cargo fmt --check`
- `cargo check`
- `cargo clippy`
- `cargo test`
- `cargo run`
- `cargo doc`
- `git status`
- `git tag`

The working tree is clean after the setup commit. `v0.8.0` points at that commit.

## Acceptance criteria

- Format, check, lint, test, run, and documentation commands succeed on the same package.
- The setup is committed.
- Tag `v0.8.0` exists on that commit.
- `v0.8.0` is submitted to the remote.
- Checking out `v0.8.0` yields the same initialized runnable package.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v0.7.0`
- Expected resulting tag: `v0.8.0`

## Restrictions

- The learner chooses remaining names and internal layout that earlier steps left open.
- These instructions state the required result. The learner runs the daily loop and writes any remaining files.
- This step ends at tag `v0.8.0`.
