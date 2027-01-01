# 01.12 - Implementation

This file is the Implementation step for [01.12 Crate and module decomposition](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.11 before this step.

## Objective and expected behavior

Startup, naming, and reporting live in separate responsibilities. The binary stays small and calls those responsibilities. The repository is tagged `v1.12.0`.

## Functional requirements

- Start from tag `v1.11.0`.
- Split startup, naming, and reporting so each responsibility has its own module or crate-root item group inside the current package.
- Keep the binary as the entry point that uses those responsibilities.
- Confirm that `cargo run` still prints the startup information.
- Commit the change and create tag `v1.12.0`.
- Submit `v1.12.0` to the remote.

## Technical constraints

- Use crate roots, modules, visibility, and paths from 01.11 and 01.12.
- Keep library behavior available to the binary through the public API.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo test`
- `cargo run`
- `git tag`

## Acceptance criteria

- Startup, naming, and reporting are separated by responsibility.
- The binary uses those responsibilities.
- Tag `v1.12.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.11.0`
- Expected resulting tag: `v1.12.0`

## Restrictions

- The learner chooses module names and the public API surface.
- These instructions state the required result. The learner writes the source.
- This step ends at tag `v1.12.0`.
