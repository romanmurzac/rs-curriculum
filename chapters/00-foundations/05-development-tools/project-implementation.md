# 00.05 - Implementation

This file is the Implementation step for [00.05 Development tools](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 00.04 before this step.

## Objective and expected behavior

`rs-runframe` uses rustfmt and Clippy as part of the project setup. The repository is tagged `v0.5.0`.

## Functional requirements

- Start from tag `v0.4.0`.
- Format the package with `cargo fmt`.
- Confirm formatting with `cargo fmt --check`.
- Lint the package with `cargo clippy`.
- Record the formatting and linting setup in the repository so a later checkout uses the same tools.
- Add a rustfmt or Clippy configuration file when the project chooses a setting other than the default.
- Record in the repository identity files when the default rustfmt and Clippy setup is the chosen setup.
- Commit the setup and create tag `v0.5.0`.
- Submit `v0.5.0` to the remote.

## Technical constraints

- Use rustfmt and Clippy from the pinned toolchain.
- Apply rustfmt, Clippy, `cargo fmt`, and `cargo clippy` from 00.05.
- Keep the library and binary layout from 00.04.

## Quality requirements, tests, and validation

Validate the tools with:

- `cargo fmt --check`
- `cargo clippy`
- `cargo build`
- `git tag`

## Acceptance criteria

- `cargo fmt --check` and `cargo clippy` succeed.
- The repository records the formatting and linting setup.
- Tag `v0.5.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v0.4.0`
- Expected resulting tag: `v0.5.0`

## Restrictions

- The learner chooses whether custom rustfmt or Clippy configuration is needed.
- These instructions state the required result. The learner writes any configuration files.
- This step ends at the formatting and linting setup and tag `v0.5.0`.
