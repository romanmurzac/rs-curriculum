# Toolchain

## Introduction

A Rust toolchain is a complete installation of the compiler and the tools that ship with it: `rustc`, Cargo, the standard library, and optional components such as rustfmt and Clippy. Professional Rust work starts from a known, updatable toolchain rather than from a compiler copied by hand.

`rustup` is the official toolchain manager. It installs Rust from the official release channels, keeps those installations updated, and selects which toolchain a command uses. This subchapter covers installation, updates, components, targets, project pinning, release channels, editions, MSRV, and the `rust-version` field.

Chapter 00.01 placed Rust in its ecosystem. This subchapter makes that ecosystem usable on a local machine. Cargo packages and project layout come next.

## Core theory

### What `rustup` installs

`rustup` is a toolchain multiplexer. It can keep several toolchains installed at once and present them through one set of commands. On Unix those commands live in `$HOME/.cargo/bin`. On Windows they live in `%USERPROFILE%\.cargo\bin`.

The `rustc` and `cargo` programs on `PATH` are proxies. When a command runs, `rustup` chooses a toolchain and forwards the invocation to the real compiler or package manager.

A toolchain specification names a release channel or version and the host platform the toolchain itself runs on. Examples include `stable`, `1.85.0`, `nightly-2026-01-15`, and `stable-x86_64-pc-windows-msvc`.

### Installation

The recommended installation path is `rustup`.

On Linux, macOS, and WSL:

```console
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, the installer is `rustup-init.exe` from [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). The default Windows toolchain uses the MSVC ABI. Compiling to an `.exe` then requires the Visual Studio linker, libraries, and Windows SDK. The installer can add those prerequisites.

After installation, a new shell should be able to run:

```console
rustc --version
cargo --version
rustup --version
```

If those commands are not found, the Cargo `bin` directory is missing from `PATH`, or the shell was not restarted after installation.

`rustup self uninstall` removes Rust and `rustup` from the machine.

### Updates

Stable Rust is released every six weeks, with occasional point releases. `rustup update` brings every installed channel to its latest release. `rustup self update` updates `rustup` itself.

A newer stable compiler is expected to keep existing stable code compiling. Updating is the normal way to receive fixes and new stable language features.

### Channels

Rust is published on three channels:

- **stable** — the current production release. This is the default and the channel used by this curriculum.
- **beta** — the next stable release, used mainly to detect regressions before they ship.
- **nightly** — a daily build that can contain unfinished features. Nightly-only topics are marked when they appear later in the curriculum.

`rustup` can also install a specific version, such as `1.85.0`, or a dated nightly, such as `nightly-2026-01-15`. Nightly builds can miss optional components. A dated nightly is the reproducible way to pin unfinished tooling.

Stable is the default for writing, testing, and shipping ordinary Rust programs.

### Components

A component is a piece of a toolchain. Some are required, such as `rustc`, `cargo`, and `rust-std` for the host. Others are optional:

- `rustfmt` formats code
- `clippy` lints code
- `rust-docs` is the local documentation opened by `rustup doc`
- `rust-analyzer` is the language server used by editors
- `rust-src` is the standard-library source used by some tools
- `miri` interprets Rust and can detect some undefined behavior

`rustup component list` shows what a toolchain offers. `rustup component add clippy` installs an extra component.

Profiles group components at install time:

- **minimal** — `rustc`, `rust-std`, and `cargo`
- **default** — minimal plus `rust-docs`, `rustfmt`, and `clippy`
- **complete** — every published component; it is not a practical install profile

The default profile is the usual local development install. Extra tools are added by name when a project needs them.

### Targets

The host is the platform the toolchain runs on. The target is the platform the compiled program will run on. By default they are the same.

`rustc` can generate code for many platforms. `rustup target add` installs the standard library for another target, for example `wasm32-unknown-unknown`. `rustup target list` shows available targets. Cross-compilation usually also needs a linker for that target; `rustup` installs the Rust standard library, not the full foreign toolchain.

Windows has two common ABIs: MSVC and GNU. The default host is MSVC. A single Windows toolchain can still add the other Windows targets when a project needs them.

### Selecting a toolchain

When `rustc` or `cargo` runs, `rustup` chooses a toolchain in this order:

1. A command-line override, such as `cargo +beta test`
2. The `RUSTUP_TOOLCHAIN` environment variable
3. A directory override or a `rust-toolchain.toml` file, preferring the one closest to the current directory
4. The default toolchain

`rustup show` reports the active toolchain and why it was chosen. `rustup default stable` sets the global default.

### `rust-toolchain.toml`

A project can pin its toolchain in source control with `rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.85.0"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

The `[toolchain]` table is required and must set at least one property. `channel` names the toolchain. `components` and `targets` add to the selected profile. `path` can point at a custom local toolchain and cannot be combined with `channel`.

The older filename `rust-toolchain` is still recognized. If both files exist in the same directory, `rust-toolchain` wins for compatibility. New projects use `rust-toolchain.toml`.

Pinning a compiler version is useful when a team, CI, and a learner must compile with the same toolchain. It is distinct from the language edition and from the minimum compiler version a package claims to support.

### Editions

An edition is a named language revision: 2015, 2018, 2021, and 2024. Editions let Rust introduce changes that would otherwise be incompatible, such as new keywords, while existing crates keep compiling.

Each package chooses its edition in `Cargo.toml`. `cargo new` currently writes `edition = "2024"`. If `edition` is omitted, Cargo assumes 2015. Crates of different editions still interoperate. Migration is largely automated with `cargo fix --edition`.

An edition is not a compiler version. A current stable compiler can compile every stable edition. Edition 2024 requires a compiler new enough to know that edition; edition 2024 became stable in Rust 1.85.0.

### MSRV and `rust-version`

MSRV means minimum supported Rust version: the oldest compiler a package claims to support.

The optional `rust-version` field in `Cargo.toml` records that claim:

```toml
[package]
name = "example"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
```

When a package is compiled with an older toolchain, Cargo reports that the Rust version is unsupported instead of failing later with a less direct syntax or library error. `--ignore-rust-version` opts out of that check.

`rust-version` is a package support policy. `rust-toolchain.toml` selects the compiler used to build. A project can develop on a pinned current stable toolchain and still declare an older `rust-version` if it intends to support older compilers. Raising `rust-version` is treated as a compatibility change for dependents.

## Syntax and semantics

Three files and a few commands carry the toolchain contract.

`rust-toolchain.toml` tells `rustup` which compiler to use in a directory tree. It does not replace `Cargo.toml`.

`Cargo.toml` tells Cargo which edition to compile with and, optionally, which Rust versions the package supports.

The compiler still decides whether a program is valid. A missing target library, an unsupported `rust-version`, or an edition the compiler does not know fails before a usable binary is produced.

Useful inspection commands:

```console
rustup show
rustup toolchain list
rustup component list
rustup target list --installed
rustc --version --verbose
```

`rustc --version --verbose` prints the compiler version, host triple, and related build information. That output is the practical identity of the active toolchain.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) verifies that `rustup`, `rustc`, and Cargo are installed and reports the active toolchain.
- [`02-progressive.md`](examples/02-progressive.md) inspects channels, components, and targets after a default installation.
- [`03-engineering.md`](examples/03-engineering.md) pins a project toolchain and records edition and `rust-version`.

Read the theory first, then run each example. Change one setting, rerun `rustup show`, and observe which toolchain becomes active.

## Common mistakes

- **Installing a compiler without `rustup`.** A distribution package can work, but it does not provide the same update, channel, component, and pinning workflow.
- **Leaving the Cargo `bin` directory off `PATH`.** Installation can succeed while `rustc` is still unavailable in the current shell.
- **Skipping the Windows linker.** On the default MSVC toolchain, Rust needs the Visual Studio build tools to produce an executable.
- **Treating nightly as the normal compiler.** Unstable features can change or disappear. Stable is the default for this curriculum.
- **Confusing edition, toolchain, and MSRV.** `edition = "2024"` selects language rules. `channel = "1.85.0"` selects a compiler. `rust-version = "1.85"` declares the oldest supported compiler.
- **Adding a target and expecting a finished cross build.** `rustup target add` installs the Rust standard library for that target. The foreign linker and system libraries are a separate requirement.
- **Using the complete profile.** It is not a supported way to install development tools. Add needed components by name.

## Engineering applications

A reproducible toolchain is part of the software, not a private machine detail:

- A repository pins the compiler so every machine and CI job builds with the same `rustc`.
- Local development uses the default profile, then adds `rust-analyzer` or `miri` when those tools are needed.
- A library publishes `rust-version` so consumers know which compilers are supported.
- A release build stays on stable unless a marked nightly feature is required.
- Cross-compilation starts by adding the target standard library, then configuring the foreign linker.

`rs-runframe` follows that model. The project is compiled with a known stable toolchain, and later project work can pin that toolchain in the repository when the baseline is authored.

## Summary

- `rustup` installs, updates, and selects Rust toolchains.
- Stable is the default channel; beta and nightly serve testing and unfinished features.
- Components add tools such as rustfmt and Clippy; targets add standard libraries for other platforms.
- `rust-toolchain.toml` pins the compiler used by a project.
- Editions select language rules. `rust-version` declares MSRV. Neither one replaces a pinned toolchain.
