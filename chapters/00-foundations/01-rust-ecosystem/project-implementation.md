# 00.01 - Implementation

This file is the Implementation step for [00.01 Rust ecosystem](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Objective and expected behavior

`rs-runframe` exists as a named project repository. The repository records the project name and is tagged `v0.1.0`.

## Functional requirements

- Work in [`rs-runframe`](https://github.com/romanmurzac/rs-runframe). Create or clone the repository when it is missing.
- Keep or add `README.md`, and name the project in that file.
- Keep `LICENSE` and `.gitignore` if they already exist. Add them when they are missing.
- Commit the named repository.
- Create the tag `v0.1.0` on that commit.
- Submit `v0.1.0` to the remote.

## Technical constraints

- Use Git for the repository history and the tag.
- Apply the ecosystem names from 00.01: Rust, Cargo, crates, and the project name.
- Keep the repository a clean engineering codebase.

## Quality requirements, tests, and validation

Validate the step with:

- `git status`
- `git tag`

The working tree is clean after the commit. `v0.1.0` points at that commit.

## Acceptance criteria

- The repository exists and names the project.
- Tag `v0.1.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: none. Start from the untagged repository.
- Expected resulting tag: `v0.1.0`

## Restrictions

- The learner chooses the wording of the project name in `README.md`.
- These instructions state the required result. The learner writes the repository files.
- This step ends at tag `v0.1.0`.
