# 00.08 - Implementation

This file is the Implementation step for [00.08 Development workflow](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first. Complete the 00.04 project configuration before this step.

## Objective and expected behavior

The configured `rs-runframe` workspace passes the local daily loop and is recorded as `v0.8.0`. That tag is the clean initialized runnable baseline for Chapter 01.

## Functional requirements

- Continue from the configured workspace created in 00.03 and 00.04.
- Format the workspace with `cargo fmt`.
- Confirm formatting with `cargo fmt --check`.
- Check the workspace with `cargo check`.
- Lint the workspace with `cargo clippy`.
- Run the workspace tests with `cargo test`.
- Build and run the default binary with `cargo run`.
- Build package documentation with `cargo doc`.
- Commit the completed setup on the repository history.
- Create the tag `v0.8.0` on that commit.
- Submit `v0.8.0` to the `rs-runframe` remote so the tagged baseline can be checked out later.

## Technical constraints

- Use the daily loop from 00.08.
- Use rustfmt and Clippy from the pinned toolchain in 00.04.
- Use the `dev` profile for the daily loop. A release build is optional at this baseline.
- Keep the repository a clean engineering codebase: no tutorial comments and no curriculum explanations.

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

- Format, check, lint, test, run, and documentation commands succeed on the same workspace.
- The setup is committed.
- Tag `v0.8.0` exists on that commit.
- `v0.8.0` is submitted to the remote.
- Checking out `v0.8.0` yields the same initialized runnable workspace.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: none. Start from the untagged workspace configured in 00.04.
- Expected resulting tag: `v0.8.0`

## Restrictions

- The learner chooses remaining names and internal layout that 00.03 and 00.04 left open.
- Do not copy command transcripts or source files from these instructions. These instructions contain no solution files.
- Do not add the later `rs-runframe` crate tree.
- Do not move or rewrite `v0.8.0` after it is published.
