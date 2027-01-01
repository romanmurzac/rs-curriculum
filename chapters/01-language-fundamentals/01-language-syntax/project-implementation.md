# 01.01 - Implementation

This file is the Implementation step for [01.01 Language syntax](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete Chapter 00 before this step.

## Objective and expected behavior

Running the `rs-runframe` binary prints the application name. The repository is tagged `v1.1.0`.

## Functional requirements

- Start from tag `v0.8.0`.
- Make the default binary print the application name with a literal print.
- Keep the library and binary layout from Chapter 00.
- Confirm that `cargo run` prints the name and exits successfully.
- Commit the change and create tag `v1.1.0`.
- Submit `v1.1.0` to the remote.

## Technical constraints

- Use statements, expressions, `println!`, and the crate layout from 01.01 and Chapter 00.
- Keep the daily loop from 00.08.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- `cargo run` prints the application name.
- Tag `v1.1.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v0.8.0`
- Expected resulting tag: `v1.1.0`

## Restrictions

- The learner chooses the printed name and the print location.
- These instructions state the required result. The learner writes the source.
- This step ends at printing the application name and tag `v1.1.0`.
