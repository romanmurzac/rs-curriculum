# 01.07 - Implementation

This file is the Implementation step for [01.07 Control flow](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.06 before this step.

## Objective and expected behavior

The binary chooses the printed status with control flow. The repository is tagged `v1.7.0`.

## Functional requirements

- Start from tag `v1.6.0`.
- Use a condition or a short loop to choose what the binary prints.
- Print a status that depends on that control flow.
- Confirm that `cargo run` prints the chosen status.
- Commit the change and create tag `v1.7.0`.
- Submit `v1.7.0` to the remote.

## Technical constraints

- Use `if`, `else`, or a loop from 01.07.
- Keep the operator result from 01.06 as a condition or loop bound when it fits.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- The printed status depends on control flow.
- Tag `v1.7.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.6.0`
- Expected resulting tag: `v1.7.0`

## Restrictions

- The learner chooses the condition, loop, and status text.
- These instructions state the required result. The learner writes the source.
- This step ends at choosing the printed status with control flow and tag `v1.7.0`.
