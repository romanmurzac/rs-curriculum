# 01.11 - Implementation

This file is the Implementation step for [01.11 Modules introduction](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.10 before this step.

## Objective and expected behavior

The print function lives in a module. The binary or library crate uses that module. The repository is tagged `v1.11.0`.

## Functional requirements

- Start from tag `v1.10.0`.
- Move the print function, and the values it needs, into a module.
- Call the function through the module path.
- Confirm that `cargo run` still prints the startup information.
- Commit the change and create tag `v1.11.0`.
- Submit `v1.11.0` to the remote.

## Technical constraints

- Use `mod`, visibility, and paths from 01.11.
- Keep the collection from 01.10 if the print still uses it.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo test`
- `cargo run`
- `git tag`

## Acceptance criteria

- The print function lives in a module.
- The crate uses that module through a path.
- Tag `v1.11.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.10.0`
- Expected resulting tag: `v1.11.0`

## Restrictions

- The learner chooses the module name and whether the module lives in the library or the binary crate.
- These instructions state the required result. The learner writes the source.
- This step ends at moving the print function into a module and tag `v1.11.0`.
