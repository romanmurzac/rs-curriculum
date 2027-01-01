# 01.02 - Implementation

This file is the Implementation step for [01.02 Variables](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 01.01 before this step.

## Objective and expected behavior

The application name lives in a binding, and the binary prints that binding. The repository is tagged `v1.2.0`.

## Functional requirements

- Start from tag `v1.1.0`.
- Store the application name in a binding.
- Print the name from that binding.
- Confirm that `cargo run` still prints the application name.
- Commit the change and create tag `v1.2.0`.
- Submit `v1.2.0` to the remote.

## Technical constraints

- Use `let`, immutability by default, and constants if a name that never changes belongs in a `const`.
- Apply bindings, `mut` only if a later assignment is required, and shadowing only if it has a clear reason.
- Keep the print introduced in 01.01.

## Quality requirements, tests, and validation

Validate the step with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo run`
- `git tag`

## Acceptance criteria

- The printed name comes from a binding or constant.
- `cargo run` prints the application name.
- Tag `v1.2.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v1.1.0`
- Expected resulting tag: `v1.2.0`

## Restrictions

- The learner chooses the binding name.
- These instructions state the required result. The learner writes the source.
- This step ends at storing the name in a binding and tag `v1.2.0`.
