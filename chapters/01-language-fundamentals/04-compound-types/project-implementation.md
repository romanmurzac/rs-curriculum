# 01.04 - Implementation

This file is the Implementation step for [01.04 Compound types](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.03 before this step.

## Objective and expected behavior

The startup values are grouped in a tuple or an array, and the binary prints values taken from that group. The repository is tagged `v1.4.0`.

## Functional requirements

- Start from tag `v1.3.0`.
- Group the application name and the numeric value in a tuple, or group repeated values of one type in an array.
- Print values read from that compound value.
- Confirm that `cargo run` still prints the startup information.
- Commit the change and create tag `v1.4.0`.
- Submit `v1.4.0` to the remote.

## Technical constraints

- Use tuples, arrays, or both, from 01.04.
- Keep the name and number from 01.02 and 01.03.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- Startup values are stored in a tuple or array.
- The binary prints values taken from that compound value.
- Tag `v1.4.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.3.0`
- Expected resulting tag: `v1.4.0`

## Restrictions

- The learner chooses tuple versus array and the field or index names used in comments or bindings.
- These instructions state the required result. The learner writes the source.
- This step ends at grouping the startup values and tag `v1.4.0`.
