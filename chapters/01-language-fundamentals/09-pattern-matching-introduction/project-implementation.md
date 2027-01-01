# 01.09 - Implementation

This file is the Implementation step for [01.09 Pattern matching introduction](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.08 before this step.

## Objective and expected behavior

The program matches a simple startup status and prints a result of that match. The repository is tagged `v1.9.0`.

## Functional requirements

- Start from tag `v1.8.0`.
- Represent a simple startup status that `match` can distinguish, using integers, characters, booleans, or string slices.
- Match that status and print the matching result.
- Confirm that `cargo run` prints the matched result.
- Commit the change and create tag `v1.9.0`.
- Submit `v1.9.0` to the remote.

## Technical constraints

- Use `match` from 01.09.
- Keep the function from 01.08. Matching can live in that function or beside it.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- The binary prints a result chosen by `match`.
- Tag `v1.9.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.8.0`
- Expected resulting tag: `v1.9.0`

## Restrictions

- The learner chooses the matched values and the printed text.
- These instructions state the required result. The learner writes the source.
- This step ends at matching a simple startup status and tag `v1.9.0`.
