# 00.02 - Implementation

This file is the Implementation step for [00.02 Toolchain](README.md). Study [`theory.md`](theory.md) and [`examples/`](examples/) first.

## Objective and expected behavior

A stable Rust toolchain is installed on the local machine and ready for Cargo work on `rs-runframe`.

After this step, a new shell can compile and run Rust programs with `rustc` and Cargo. The default development components used later in Chapter 00 are available: rustfmt, Clippy, and local documentation.

## Functional requirements

- Install Rust with the official `rustup` installer for the current operating system.
- On Windows, complete the default MSVC toolchain prerequisites when the installer requests them.
- Confirm that `rustc`, `cargo`, and `rustup` run from a new shell.
- Use the stable channel as the default toolchain.
- Ensure that `rustfmt`, `clippy`, and `rust-docs` are installed for that toolchain.
- Record the installed compiler, Cargo, and rustup versions for later comparison.

The project repository is not initialized in this step.

## Technical constraints

- Use `rustup`. Do not install the compiler by copying binaries by hand.
- Use stable Rust. Beta and nightly stay out of this first setup.
- Apply the installation, update, channel, component, and verification material from 00.02.
- Keep the toolchain on `PATH` through the Cargo `bin` directory used by `rustup`.

## Quality requirements, tests, and validation

Validate the install with:

- `rustc --version`
- `cargo --version`
- `rustup --version`
- `rustup show`
- `rustup component list --installed`

`rustup show` reports the active stable toolchain. The installed component list includes rustfmt, Clippy, and rust-docs.

## Acceptance criteria

- `rustc --version`, `cargo --version`, and `rustup --version` succeed in a new shell.
- The active toolchain is stable.
- rustfmt, Clippy, and rust-docs are installed.
- `rs-runframe` is unchanged.

## Starting tag and expected resulting tag

- Project repository: [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe)
- Starting tag: none. This step does not check out a project tag.
- Expected resulting tag: none. This step does not change `rs-runframe`.

## Restrictions

- The learner chooses the install method that matches the operating system, within the official `rustup` path.
- Do not copy installer transcripts into `rs-runframe`.
- Do not add project files in this step.
- Do not create `v0.8.0` yet.
