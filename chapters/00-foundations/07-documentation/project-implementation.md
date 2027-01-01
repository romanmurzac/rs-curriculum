# 00.07 - Implementation

This file is the Implementation step for [00.07 Documentation](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 00.06 before this step.

## Objective and expected behavior

The `rs-runframe` library crate has crate-level documentation. `cargo doc` builds that documentation. The repository is tagged `v0.7.0`.

## Functional requirements

- Start from tag `v0.6.0`.
- Add crate-level documentation to the library crate.
- Document the public library item introduced in 00.04.
- Build package documentation with `cargo doc`.
- Commit the documentation and create tag `v0.7.0`.
- Submit `v0.7.0` to the remote.

## Technical constraints

- Use rustdoc comments: `//!` for the crate and `///` for public items.
- Apply rustdoc, `cargo doc`, and crate documentation from 00.07.
- Keep the compilation and tooling setup from 00.05 and 00.06.

## Quality requirements, tests, and validation

Validate documentation with:

- `cargo doc`
- `cargo test`
- `git tag`

`cargo test` includes doctests when the documentation contains examples.

## Acceptance criteria

- The library crate has crate-level documentation.
- Public library items used by the binary are documented.
- `cargo doc` succeeds.
- Tag `v0.7.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v0.6.0`
- Expected resulting tag: `v0.7.0`

## Restrictions

- The learner chooses the documentation wording.
- These instructions state the required result. The learner writes the documentation comments.
- This step ends at crate documentation and tag `v0.7.0`.
