# 01.03 - Implementation

This file is the Implementation step for [01.03 Primitive types](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.02 before this step.

## Objective and expected behavior

The binary prints the application name together with a numeric version or count of a known primitive type. The repository is tagged `v1.3.0`.

## Functional requirements

- Start from tag `v1.2.0`.
- Add a numeric version or count with an explicit primitive type.
- Print that number with the application name.
- Confirm that `cargo run` prints both values.
- Commit the change and create tag `v1.3.0`.
- Submit `v1.3.0` to the remote.

## Technical constraints

- Use integer, floating-point, boolean, or character types from 01.03. A version or count is an integer unless there is a clear reason for another primitive.
- Keep the name binding from 01.02.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- The binary prints the application name and a typed number.
- Tag `v1.3.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.2.0`
- Expected resulting tag: `v1.3.0`

## Restrictions

- The learner chooses the number, its meaning, and its type.
- These instructions state the required result. The learner writes the source.
- This step ends at a typed number beside the name and tag `v1.3.0`.
