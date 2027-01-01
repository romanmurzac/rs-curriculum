# 00.02 - Implementation

This file is the Implementation step for [00.02 Toolchain](README.md). Study [`theory.md`](theory.md), [`examples/`](examples/), and [`project-explanation.md`](project-explanation.md) first. Complete 00.01 before this step.

## Objective and expected behavior

A stable Rust toolchain is installed, and `rs-runframe` pins that toolchain. The repository is tagged `v0.2.0`.

## Functional requirements

- Install Rust with the official `rustup` installer for the current operating system.
- Confirm that `rustc`, `cargo`, and `rustup` run from a new shell.
- Use the stable channel as the default toolchain.
- Ensure that `rustfmt`, `clippy`, and `rust-docs` are installed.
- Start from tag `v0.1.0`.
- Add `rust-toolchain.toml` at the repository root.
- Pin the stable channel and include rustfmt and Clippy in that pin.
- Commit the pin and create tag `v0.2.0`.
- Submit `v0.2.0` to the remote.

## Technical constraints

- Use `rustup` for installation, updates, and toolchain selection.
- Use the `rust-toolchain.toml` filename.
- Apply installation, channels, components, and `rust-toolchain.toml` from 00.02.
- Keep the toolchain on `PATH` through the Cargo `bin` directory used by `rustup`.

## Quality requirements, tests, and validation

Validate the install and pin with:

- `rustc --version`
- `cargo --version`
- `rustup --version`
- `rustup show`
- `rustup component list --installed`
- `git tag`

`rustup show` from the repository root reports that the active toolchain comes from `rust-toolchain.toml`.

## Acceptance criteria

- The stable toolchain and the required components are installed.
- `rust-toolchain.toml` pins stable and includes rustfmt and Clippy.
- Tag `v0.2.0` exists and is submitted to the remote.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: `v0.1.0`
- Expected resulting tag: `v0.2.0`

## Restrictions

- The learner chooses the install method that matches the operating system, within the official `rustup` path.
- These instructions state the required result. The learner writes `rust-toolchain.toml`.
- This step ends at tag `v0.2.0`.
