# 01.06 - Implementation

This file is the Implementation step for [01.06 Operators](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.05 before this step.

## Objective and expected behavior

The program compares or combines startup values with operators, and the binary prints a result of that comparison or combination. The repository is tagged `v1.6.0`.

## Functional requirements

- Start from tag `v1.5.0`.
- Compare or combine the numeric version, count, or a related flag with operators.
- Print the comparison or combination result with the startup information.
- Confirm that `cargo run` prints the result.
- Commit the change and create tag `v1.6.0`.
- Submit `v1.6.0` to the remote.

## Technical constraints

- Use arithmetic, comparison, or logical operators from 01.06.
- Keep the name handling from 01.05.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- The binary prints a value produced by an operator.
- Tag `v1.6.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.5.0`
- Expected resulting tag: `v1.6.0`

## Restrictions

- The learner chooses the operator and the printed result.
- These instructions state the required result. The learner writes the source.
- This step ends at comparing or combining startup values and tag `v1.6.0`.
