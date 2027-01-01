# Chapter 00 - Project mapping

This file records how each Chapter 00 subchapter changes [`rs-runframe`](https://github.com/romanmurzac/rs-runframe).

Chapter 00 starts from the untagged `rs-runframe` repository. Each subchapter can add a small project increment, so each subchapter produces a `v0.x.0` tag. 00.08 produces `v0.8.0`, a clean initialized runnable project. A subchapter can record additional patch tags if a later checkpoint is needed.

This file does not contain implementation instructions.

| ID | Subchapter | Project change | Starting tag | Resulting tag |
|---|---|---|---|---|
| 00.01 | Rust ecosystem | Create or claim the repository and record the project name | untagged repository | `v0.1.0` |
| 00.02 | Toolchain | Install the toolchain and pin it in the repository | `v0.1.0` | `v0.2.0` |
| 00.03 | Cargo | Initialize a small runnable Cargo package | `v0.2.0` | `v0.3.0` |
| 00.04 | Project structure | Add the library and binary layout | `v0.3.0` | `v0.4.0` |
| 00.05 | Development tools | Record rustfmt and Clippy in the daily project setup | `v0.4.0` | `v0.5.0` |
| 00.06 | Compilation | Confirm debug and release builds of the current project | `v0.5.0` | `v0.6.0` |
| 00.07 | Documentation | Add crate-level documentation | `v0.6.0` | `v0.7.0` |
| 00.08 | Development workflow | Validate the daily loop and create `v0.8.0` | `v0.7.0` | `v0.8.0` |

Chapter 00 produces `v0.8.0`. Chapter 01 starts from that tag.
