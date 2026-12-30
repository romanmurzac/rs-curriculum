# 00.04 - Implementation

This file is the Implementation step for [00.04 Project structure](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first. Complete the 00.03 workspace initialization before this step.

## Objective and expected behavior

The `rs-runframe` workspace has a reproducible toolchain pin and a conventional Cargo layout. A later chapter can add crates without changing this outer shape.

## Functional requirements

- Continue from the workspace created in 00.03.
- Add `rust-toolchain.toml` at the workspace root.
- Pin the stable channel.
- Include the rustfmt and Clippy components in that pin.
- Give the runnable package a library crate and a small binary that uses that library.
- Keep `Cargo.toml` edition and `rust-version` consistent with the pinned stable toolchain. Edition 2024 requires a compiler new enough for that edition.
- Keep tests in the conventional places: unit tests next to library code, and an integration test under `tests/` if the package exposes library behavior.
- Confirm that the workspace still builds and runs after the layout change.

Do not split the project into the later crate tree. Configure the current small workspace.

## Technical constraints

- Use `rust-toolchain.toml`, not the older `rust-toolchain` filename.
- Keep one `Cargo.lock` and one `target/` directory at the workspace root.
- Place crate roots where Cargo auto-discovers them: `src/lib.rs` and `src/main.rs` for a library plus default binary.
- Apply layout, crate roots, tests, and the workspace overview from 00.04.
- Apply `rust-toolchain.toml`, edition, and `rust-version` from 00.02.

## Quality requirements, tests, and validation

Validate the configured workspace with:

- `rustup show` from the workspace root
- `cargo build`
- `cargo run`
- `cargo test`

`rustup show` reports that the active toolchain comes from `rust-toolchain.toml`.

## Acceptance criteria

- `rust-toolchain.toml` pins stable and includes rustfmt and Clippy.
- The package has a library crate and a binary that uses it.
- Edition and `rust-version` are declared.
- `cargo build`, `cargo run`, and `cargo test` succeed.
- The workspace still contains no tutorial comments and no curriculum explanations.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: none. Start from the untagged workspace created in 00.03.
- Expected resulting tag: none. This step changes the working tree. `v0.8.0` is created in 00.08.

## Restrictions

- The learner chooses library and binary names, module names, and the first public function.
- Do not copy layout listings or source files from these instructions. These instructions contain no solution files.
- Do not add the later `rs-runframe` crate tree.
- Do not create `v0.8.0` yet.
