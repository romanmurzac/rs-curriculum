# 01.08 - Implementation

This file is the Implementation step for [01.08 Functions](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.07 before this step.

## Objective and expected behavior

The print of the application name or startup status lives in a function. The binary calls that function. The repository is tagged `v1.8.0`.

## Functional requirements

- Start from tag `v1.7.0`.
- Move the print into a function.
- Call that function from the binary entry point.
- Confirm that `cargo run` still prints the startup information.
- Commit the change and create tag `v1.8.0`.
- Submit `v1.8.0` to the remote.

## Technical constraints

- Use function definition, parameters, and return values from 01.08.
- Keep the control flow from 01.07, either inside the function or at the call site.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo test`
- `cargo run`
- `git tag`

A unit test for the function is useful when the function returns a value the test can check.

## Acceptance criteria

- The print is performed by a named function.
- The binary entry point calls that function.
- Tag `v1.8.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.7.0`
- Expected resulting tag: `v1.8.0`

## Restrictions

- The learner chooses the function name, parameters, and return type.
- These instructions state the required result. The learner writes the source.
- This step ends at moving the print into a function and tag `v1.8.0`.
