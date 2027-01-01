# 00.06 - Implementation

This file is the Implementation step for [00.06 Compilation](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 00.05 before this step.

## Objective and expected behavior

The current `rs-runframe` package compiles in the debug profile and in the release profile. The repository records that compilation setup and is tagged `v0.6.0`.

## Functional requirements

- Start from tag `v0.5.0`.
- Confirm that `cargo check` and `cargo build` succeed.
- Confirm that `cargo build --release` succeeds.
- Record the compilation commands used for the daily debug build and the release build.
- Commit the compilation setup and create tag `v0.6.0`.
- Submit `v0.6.0` to the remote.

## Technical constraints

- Use Cargo as the only build entry point.
- Apply check, build, profiles, and compiler diagnostics from 00.06.
- Keep rustfmt and Clippy from 00.05.

## Quality requirements, tests, and validation

Validate compilation with:

- `cargo check`
- `cargo build`
- `cargo build --release`
- `git tag`

## Acceptance criteria

- Debug check and build succeed.
- Release build succeeds.
- The repository records the debug and release compilation commands.
- Tag `v0.6.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v0.5.0`
- Expected resulting tag: `v0.6.0`

## Restrictions

- The learner chooses where the compilation commands are recorded.
- These instructions state the required result. The learner records the compilation setup.
- This step ends at the debug and release compilation record and tag `v0.6.0`.
