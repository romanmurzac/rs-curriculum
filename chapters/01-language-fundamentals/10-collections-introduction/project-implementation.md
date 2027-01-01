# 01.10 - Implementation

This file is the Implementation step for [01.10 Collections introduction](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.09 before this step.

## Objective and expected behavior

The program keeps a small list of names or steps and uses that list while printing startup information. The repository is tagged `v1.10.0`.

## Functional requirements

- Start from tag `v1.9.0`.
- Store a small list of names or steps in a `Vec`, or in a `HashMap` when a name-to-status lookup is clearer.
- Use that collection when printing startup information.
- Confirm that `cargo run` prints information taken from the collection.
- Commit the change and create tag `v1.10.0`.
- Submit `v1.10.0` to the remote.

## Technical constraints

- Use the collection types from 01.10.
- Keep matching from 01.09 if it still decides a status.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- The program stores and uses a small collection.
- Tag `v1.10.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.9.0`
- Expected resulting tag: `v1.10.0`

## Restrictions

- The learner chooses the collection type and the stored values.
- These instructions state the required result. The learner writes the source.
- This step ends at a small collection of names or steps and tag `v1.10.0`.
