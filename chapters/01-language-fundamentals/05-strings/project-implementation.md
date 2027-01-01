# 01.05 - Implementation

This file is the Implementation step for [01.05 Strings](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.04 before this step.

## Objective and expected behavior

The printed name is built or adjusted with string operations. The repository is tagged `v1.5.0`.

## Functional requirements

- Start from tag `v1.4.0`.
- Store or assemble the application name with `String` or `&str` operations such as a prefix, suffix, trim, or concatenation.
- Print the resulting name.
- Confirm that `cargo run` prints the adjusted name.
- Commit the change and create tag `v1.5.0`.
- Submit `v1.5.0` to the remote.

## Technical constraints

- Use `String`, `&str`, and the string operations from 01.05.
- Keep the compound startup values from 01.04 if they still hold the name.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- The printed name is produced by a string operation.
- Tag `v1.5.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.4.0`
- Expected resulting tag: `v1.5.0`

## Restrictions

- The learner chooses the string operation and the resulting printed text.
- These instructions state the required result. The learner writes the source.
- This step ends at string handling of the printed name and tag `v1.5.0`.
