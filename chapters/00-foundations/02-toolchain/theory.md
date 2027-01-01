# Toolchain

## Introduction

A Rust toolchain is a complete installation of the compiler and the tools that ship with it: `rustc`, Cargo, the standard library, and optional components such as rustfmt and Clippy. `rustc` is the compiler that translates Rust source into a native binary or library. Cargo is the package manager and build tool that usually invokes that compiler. The standard library is the set of crates that ship with Rust and are available without a crates.io dependency. A component is a piece of a toolchain, such as the formatter or the linter. Professional Rust work starts from a known, updatable toolchain. A compiler copied by hand leaves updates, channels, components, and pinning without a manager.

`rustup` is the official toolchain manager. A toolchain manager installs compiler installations, keeps them updated, and selects which installation a command uses. `rustup` installs Rust from the official release channels, keeps those installations updated, and selects which toolchain a command uses. A release channel is a named stream of compiler builds, such as stable or nightly. This subchapter covers installation, updates, components, targets, project pinning, release channels, editions, MSRV, and the `rust-version` field.

Chapter 00.01 placed Rust in its ecosystem. This subchapter makes that ecosystem usable on a local machine. Cargo packages and project layout come next.

## Core theory

### What `rustup` installs

`rustup` is a toolchain multiplexer. A multiplexer is a program that can keep several related installations available and present them through one set of commands. `rustup` can keep several toolchains installed at once and present them through one set of commands. The language and the daily workflow need this because a learner, a CI job, and a pinned project may need a known compiler, while a second channel can still be installed for testing. A small check uses this multiplexer directly: the learner runs `rustc --version`, `rustup` selects the active toolchain, and the real compiler prints its version. `rustup` checks that a toolchain is installed and that the selection rules can name one. When no toolchain can be selected, the command fails and no compiler version is printed.

On Unix those commands live in `$HOME/.cargo/bin`. Unix here means Linux, macOS, and similar systems. `$HOME` is the current user’s home directory. On Windows they live in `%USERPROFILE%\.cargo\bin`. `%USERPROFILE%` is the Windows home directory for the current user. These directories are called the Cargo `bin` directory. A shell finds `rustc`, `cargo`, and `rustup` only when that directory is on `PATH`. `PATH` is the list of directories the shell searches for commands.

The `rustc` and `cargo` programs on `PATH` are proxies. A proxy is a small program that receives a command and forwards it to the real tool. When a command runs, `rustup` chooses a toolchain and forwards the invocation to the real compiler or package manager. The learner types `rustc --version` or `cargo --version`. `rustup` selects the active toolchain, then the real `rustc` or Cargo prints its version. `rustup` checks the selection rules described later on this page. When the proxy is missing from `PATH`, the shell reports that the command is not found, and no compiler runs.

A toolchain specification names a release channel or version and the host platform the toolchain itself runs on. The host platform is the operating system and processor the toolchain runs on. Examples include `stable`, `1.85.0`, `nightly-2026-01-15`, and `stable-x86_64-pc-windows-msvc`. `stable` names the current production channel. `1.85.0` names a specific compiler version. `nightly-2026-01-15` names a dated nightly build. `stable-x86_64-pc-windows-msvc` names the stable channel for a 64-bit Windows host that uses the MSVC ABI. `rustup` uses this name when it installs, lists, or selects a toolchain. When the named toolchain is missing, `rustup` reports that it is not installed, and the command cannot be forwarded.

### Installation

Installation is the act of placing a toolchain on a machine so that `rustc`, Cargo, and `rustup` can run. The recommended installation path is `rustup`. A recommended path exists so every machine receives official releases, updates, components, and pinning through the same manager.

On Linux, macOS, and WSL:

```console
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

`curl` downloads the installer over HTTPS. The flags require a secure protocol and make `curl` fail on an HTTP error. `sh` runs the installer script. WSL is the Windows Subsystem for Linux, a Linux environment on Windows.

On Windows, the installer is `rustup-init.exe` from [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). The default Windows toolchain uses the MSVC ABI. The MSVC ABI is the Microsoft application binary interface: the calling and linking rules used by Microsoft’s C and C++ toolchain. Compiling to an `.exe` then requires the Visual Studio linker, libraries, and Windows SDK. A linker is the program that combines compiled object files into an executable. The Windows SDK is the set of headers and libraries needed to produce a Windows program. The installer can add those prerequisites.

After installation, a new shell should be able to run:

```console
rustc --version
cargo --version
rustup --version
```

Each command asks one tool for its version string. `rustup` selects the active toolchain for `rustc` and `cargo`. A successful result prints a version. When those commands are not found, the Cargo `bin` directory is missing from `PATH`, or the shell was not restarted after installation. A new shell is required because an already open shell may still hold the old `PATH`.

`rustup self uninstall` removes Rust and `rustup` from the machine. After that command, the version checks fail because the tools are gone.

### Updates

An update replaces an installed channel with a newer release of the same channel. Stable Rust is released every six weeks, with occasional point releases. A six-week release is a new stable compiler that includes completed work from the beta channel. A point release is a smaller correction between those six-week releases.

`rustup update` brings every installed channel to its latest release. `rustup self update` updates `rustup` itself. The learner runs these commands when a newer compiler or a newer toolchain manager is needed. `rustup` checks the official release sources and installs the newer builds. When a network fetch fails, the installed toolchain stays at its previous version and the command reports the failure.

A newer stable compiler is expected to keep existing stable code compiling. Updating is the normal way to receive fixes and new stable language features. A program that compiled on an earlier stable compiler is expected to compile again after a stable update. When a program depends on unfinished nightly features, a stable update does not guarantee that those features still exist.

### Channels

A channel is a named stream of compiler releases. Rust is published on three channels. Channels exist so production work, pre-release testing, and unfinished features can use different compilers without mixing those purposes.

- **stable** — the current production release. This is the default and the channel used by this curriculum. A production release is a compiler the project treats as ready for ordinary programs.
- **beta** — the next stable release, used mainly to detect regressions before they ship. A regression is a change that breaks something that previously worked.
- **nightly** — a daily build that can contain unfinished features. Nightly-only topics are marked when they appear later in the curriculum. An unfinished feature can change or disappear.

`rustup` can also install a specific version, such as `1.85.0`, or a dated nightly, such as `nightly-2026-01-15`. A versioned install is useful when a project, a book, or a CI job must compile with one known compiler. Nightly builds can miss optional components. A dated nightly is the reproducible way to pin unfinished tooling. Reproducible means a later install of the same dated nightly is the same compiler build.

A command such as `rustup default stable` sets the global default channel. `rustup show` reports the active toolchain. `rustup` checks that the requested channel or version is installed, or installs it when asked. When a requested nightly is missing a component, a later `rustfmt` or Clippy command fails until that component is available for that nightly or a dated nightly that includes it is chosen.

Stable is the default for writing, testing, and shipping ordinary Rust programs.

### Components

A component is a piece of a toolchain. Some are required, such as `rustc`, `cargo`, and `rust-std` for the host. `rust-std` is the compiled standard library for a target. The host is the platform the toolchain runs on. Required components are needed so a program can be compiled and linked against the standard library of that host.

Others are optional:

- `rustfmt` formats code. Formatting rewrites layout such as indentation and wrapping.
- `clippy` lints code. Linting reports common mistakes and non-idiomatic style.
- `rust-docs` is the local documentation opened by `rustup doc`.
- `rust-analyzer` is the language server used by editors.
- `rust-src` is the standard-library source used by some tools.
- `miri` interprets Rust and can detect some undefined behavior. Undefined behavior is a program state in which the language standard imposes no required result.

`rustup component list` shows what a toolchain offers. `rustup component add clippy` installs an extra component. The learner adds a component by name when a project needs that tool. `rustup` checks that the component exists for the active toolchain. When the component is missing, a command such as `cargo clippy` or `rustup doc` fails because the tool is absent. Nightly toolchains can miss optional components, which is one reason a dated nightly is used when unfinished tooling must be pinned.

Profiles group components at install time. A profile is a named set of components chosen when a toolchain is first installed.

- **minimal** — `rustc`, `rust-std`, and `cargo`
- **default** — minimal plus `rust-docs`, `rustfmt`, and `clippy`
- **complete** — every published component. Local development uses the default profile and adds extra components by name.

The default profile is the usual local development install. Extra tools are added by name when a project needs them. A learner who installs the complete profile receives every published component, including tools that are incomplete or rarely used. Local development adds the needed component by name after the default install.

### Targets

The host is the platform the toolchain runs on. The target is the platform the compiled program will run on. By default they are the same. A platform here is a combination of processor, operating system, and ABI. Defaulting the target to the host is what lets `cargo build` produce a binary that the current machine can run.

`rustc` can generate code for many platforms. Cross-compilation is the act of compiling on one platform for a program that will run on another. `rustup target add` installs the standard library for another target, for example `wasm32-unknown-unknown`. `wasm32-unknown-unknown` is a WebAssembly target. `rustup target list` shows available targets. Cross-compilation usually also needs a linker for that target. `rustup` installs the Rust standard library for that target. The foreign linker and system libraries remain a separate requirement. A foreign toolchain is the linker and system libraries of the other platform.

A command such as `rustup target add wasm32-unknown-unknown` asks `rustup` to download `rust-std` for that target. `rustup` checks that the target name is known and that the standard library is available for the active toolchain. When the target library is missing, a later compile for that target fails because `rustc` cannot link against the standard library of that platform. When the target library is present and the foreign linker is missing, compilation still fails, because `rustup` did not install that linker.

Windows has two common ABIs: MSVC and GNU. GNU here is the ABI used by the MinGW family of Windows tools. The default host is MSVC. A single Windows toolchain can still add the other Windows targets when a project needs them.

### Selecting a toolchain

Toolchain selection is the rule `rustup` uses to decide which installed compiler a command will run. Selection is needed because several toolchains can be installed, and a directory, an environment variable, or a command-line flag may request a specific one.

When `rustc` or `cargo` runs, `rustup` chooses a toolchain in this order:

1. A command-line override, such as `cargo +beta test`. An override is an explicit request that outranks later rules. `+beta` asks for the beta toolchain for that one command.
2. The `RUSTUP_TOOLCHAIN` environment variable. An environment variable is a named value the shell passes to programs.
3. A directory override or a `rust-toolchain.toml` file, preferring the one closest to the current directory. A directory override is a `rustup` setting that binds a directory tree to a toolchain. `rust-toolchain.toml` is the project pin file described in the next section.
4. The default toolchain. The default is the toolchain `rustup default` last set.

`rustup show` reports the active toolchain and why it was chosen. `rustup default stable` sets the global default. The learner runs `rustup show` after changing a pin or an override and reads which rule won. `rustup` walks the selection order from the first rule to the last. When a higher-priority rule names a toolchain that is not installed, `rustup` reports that missing toolchain and the command does not run the default compiler in its place.

### `rust-toolchain.toml`

A project pin is a file in source control that tells `rustup` which toolchain a directory tree should use. Pinning is needed when a team, CI, and a learner must compile with the same toolchain. A project can pin its toolchain in source control with `rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.85.0"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

TOML is a configuration file format made of tables and keys. The `[toolchain]` table is required and must set at least one property. `channel` names the toolchain. `components` and `targets` add to the selected profile. `path` can point at a custom local toolchain and cannot be combined with `channel`. A custom local toolchain is a compiler installation that lives at a filesystem path.

The older filename `rust-toolchain` is still recognized. If both files exist in the same directory, `rust-toolchain` wins for compatibility. New projects use `rust-toolchain.toml`.

The learner places `rust-toolchain.toml` at the repository root and then runs `rustup show` from that directory. `rustup` reads the nearest pin file and selects that channel. When `[toolchain]` is missing, or when no property is set, the file is invalid and `rustup` cannot use it as a pin. When `path` and `channel` are both present, the file is invalid because those two keys cannot be combined. When the pinned channel is not installed, `rustup` reports that the toolchain is missing until it is installed.

Pinning a compiler version is useful when a team, CI, and a learner must compile with the same toolchain. It is distinct from the language edition and from the minimum compiler version a package claims to support. Those two later notions are explained in the next sections.

### Editions

An edition is a named language revision: 2015, 2018, 2021, and 2024. A language revision is a published set of language rules. Editions exist so Rust can introduce changes that would otherwise be incompatible, such as new keywords, while existing crates keep compiling. A keyword is a reserved word with a special meaning. A crate is a library or an executable; Chapter 00.03 explains crates in full.

Each package chooses its edition in `Cargo.toml`. `Cargo.toml` is the package manifest; Chapter 00.03 teaches that file. `cargo new` currently writes `edition = "2024"`. If `edition` is omitted, Cargo assumes 2015. Crates of different editions still interoperate. Interoperate means a crate compiled with one edition can depend on a crate compiled with another edition. Migration is largely automated with `cargo fix --edition`. Migration is the process of updating source so it follows a newer edition.

A small package records `edition = "2024"` in its manifest. Cargo passes that edition to the compiler. The compiler checks the source against the rules of that edition. When the source uses a form that the chosen edition rejects, compilation fails and no binary is produced. When `edition` is omitted, Cargo assumes 2015, and source written only for a later edition can fail under those older rules.

An edition is a named language revision. A compiler version is the release of `rustc` that compiles source. A current stable compiler can compile every stable edition. Edition 2024 requires a compiler new enough to know that edition; edition 2024 became stable in Rust 1.85.0. A compiler older than 1.85.0 does not know edition 2024. Compilation then fails because the compiler cannot select those language rules.

### MSRV and `rust-version`

MSRV means minimum supported Rust version: the oldest compiler a package claims to support. A support claim is a promise to people who compile the package. MSRV exists so a consumer can know which compiler versions are expected to build the package.

The optional `rust-version` field in `Cargo.toml` records that claim:

```toml
[package]
name = "example"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
```

`name` and `version` identify the package. `edition` selects language rules. `rust-version` records the oldest compiler the package claims to support.

When a package is compiled with an older toolchain, Cargo reports that the Rust version is unsupported. That report appears as soon as Cargo compares the compiler with `rust-version`. `--ignore-rust-version` opts out of that check. The learner compiles with a compiler older than the declared `rust-version` and reads Cargo’s unsupported-version report. Cargo compares the active compiler version with the declared field. When the active compiler is older, Cargo stops before a usable binary is produced. When `--ignore-rust-version` is passed, Cargo skips that comparison, and a later compiler error may then appear if the older compiler cannot build the source.

`rust-version` is a package support policy. `rust-toolchain.toml` selects the compiler used to build. A project can develop on a pinned current stable toolchain and still declare an older `rust-version` if it intends to support older compilers. Raising `rust-version` is treated as a compatibility change for dependents. A dependent is a package that uses this package as a library. Raising the minimum compiler can force those dependents onto a newer toolchain.

## Syntax and semantics

Three files and a few commands carry the toolchain contract. A toolchain contract is the set of facts a machine and a repository must record so that every build uses a known compiler, edition, and support claim.

`rust-toolchain.toml` tells `rustup` which compiler to use in a directory tree. `Cargo.toml` remains the package manifest. `Cargo.toml` tells Cargo which edition to compile with and, optionally, which Rust versions the package supports. The compiler still decides whether a program is valid.

A missing target library, an unsupported `rust-version`, or an edition the compiler does not know fails before a usable binary is produced. The learner who sees that failure inspects the pin, the manifest, and `rustup show`. The tools check, in order, which compiler is active, which edition the package declared, whether the compiler knows that edition, and whether the compiler is at least as new as `rust-version` when that field is present.

Useful inspection commands:

```console
rustup show
rustup toolchain list
rustup component list
rustup target list --installed
rustc --version --verbose
```

`rustup show` reports the active toolchain and the selection reason. `rustup toolchain list` names installed toolchains. `rustup component list` shows components for the active toolchain. `rustup target list --installed` shows installed target libraries. `rustc --version --verbose` prints the compiler version, host triple, and related build information. A host triple is the compact platform name such as `x86_64-pc-windows-msvc`. That output is the practical identity of the active toolchain.

When a pin file, a missing target, or an unknown edition is the cause of a failed build, these commands are the first inspection. They report the toolchain state the compiler later uses.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.md`](examples/01-minimal.md) verifies that `rustup`, `rustc`, and Cargo are installed and reports the active toolchain.
- [`02-progressive.md`](examples/02-progressive.md) inspects channels, components, and targets after a default installation.
- [`03-engineering.md`](examples/03-engineering.md) pins a project toolchain and records edition and `rust-version`.

Read the theory first, then run each example. Change one setting, rerun `rustup show`, and observe which toolchain becomes active.

## Common mistakes

- **Installing a compiler without `rustup`.** A distribution package can work, but it does not provide the same update, channel, component, and pinning workflow. Later commands such as `rustup update` and `rust-toolchain.toml` then have no manager to honor them.
- **Leaving the Cargo `bin` directory off `PATH`.** Installation can succeed while `rustc` is still unavailable in the current shell. The version commands are not found, and no compiler runs.
- **Skipping the Windows linker.** On the default MSVC toolchain, Rust needs the Visual Studio build tools to produce an executable. Compilation then fails at the link step, after `rustc` has translated the source.
- **Treating nightly as the normal compiler.** Unstable features can change or disappear. Stable is the default for this curriculum.
- **Confusing edition, toolchain, and MSRV.** `edition = "2024"` selects language rules. `channel = "1.85.0"` selects a compiler. `rust-version = "1.85"` declares the oldest supported compiler. Changing one of these three does not change the other two.
- **Adding a target and expecting a finished cross build.** `rustup target add` installs the Rust standard library for that target. The foreign linker and system libraries are a separate requirement. A compile for the new target can still fail when that linker is missing.
- **Using the complete profile.** Local development installs the default profile and adds needed components by name.

## Engineering applications

A reproducible toolchain is part of the software. Every machine and CI job can read the same pin:

- A repository pins the compiler so every machine and CI job builds with the same `rustc`.
- Local development uses the default profile, then adds `rust-analyzer` or `miri` when those tools are needed.
- A library publishes `rust-version` so consumers know which compilers are supported.
- A release build stays on stable unless a marked nightly feature is required.
- Cross-compilation starts by adding the target standard library, then configuring the foreign linker.

`rs-runframe` follows that model. Chapter 00.02 installs the toolchain and pins it in the repository with `rust-toolchain.toml`, then tags the repository `v0.2.0`. The pin records a known stable toolchain so a later checkout uses the same compiler. Cargo initialization belongs to Chapter 00.03.

## Summary

- `rustup` installs, updates, and selects Rust toolchains.
- Stable is the default channel; beta and nightly serve testing and unfinished features.
- Components add tools such as rustfmt and Clippy; targets add standard libraries for other platforms.
- `rust-toolchain.toml` pins the compiler used by a project.
- Editions select language rules. `rust-version` declares MSRV. A pinned toolchain selects the compiler used to build.
- Chapter 00.02 installs the toolchain, pins `rust-toolchain.toml`, and tags `v0.2.0`.
