# 00.03 - Implementation

This file is the Implementation step for [00.03 Cargo](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first. Complete the 00.02 toolchain setup before this step.

## Objective and expected behavior

`rs-runframe` becomes a small runnable Cargo workspace. Cargo can build and run a binary from that workspace. The repository remains a clean engineering codebase.

## Functional requirements

- Work in the existing `rs-runframe` repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe).
- Keep the existing `README.md`, `LICENSE`, and `.gitignore`.
- Initialize a Cargo workspace that is small and runnable.
- Give the workspace at least one package that produces a binary Cargo can run.
- Use Cargo to create or initialize that package. `cargo new` and `cargo init` are the tools from 00.03.
- Commit `Cargo.lock` with the workspace.
- Confirm that `cargo build` and `cargo run` succeed from the workspace.

Do not create the full later crate tree. One runnable package is enough at this baseline.

## Technical constraints

- Use Cargo, not a hand-written `rustc` invocation, as the project build entry point.
- Keep package metadata in `Cargo.toml`.
- Use a current stable edition. `cargo new` currently writes `edition = "2024"`.
- Apply packages, crates, manifests, lock files, `cargo build`, and `cargo run` from 00.03.
- Keep source under the conventional Cargo layout. Layout details continue in 00.04.

## Quality requirements, tests, and validation

Validate the initialized workspace with:

- `cargo build`
- `cargo run`

The build writes artifacts under `target/`. The run starts the workspace binary and exits successfully.

## Acceptance criteria

- The repository contains a Cargo workspace and at least one runnable package.
- `cargo build` succeeds.
- `cargo run` starts the binary and exits successfully.
- `Cargo.lock` is present.
- Existing license and ignore files remain.
- The repository still contains no tutorial comments and no curriculum explanations.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: none. Start from the untagged repository after the 00.02 toolchain is installed.
- Expected resulting tag: none. This step changes the working tree. `v0.8.0` is created in 00.08.

## Restrictions

- The learner chooses package names and the first binary message.
- Do not copy a generated `Cargo.toml` or `src/main.rs` from these instructions. These instructions contain no solution files.
- Do not add the later `rs-runframe` crate tree.
- Do not create `v0.8.0` yet.
