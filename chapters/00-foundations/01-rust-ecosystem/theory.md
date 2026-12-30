# Rust ecosystem

## Introduction

Rust is a systems programming language designed to produce reliable and efficient software. It gives the programmer control over memory, layout, and performance, and it uses the compiler to reject whole classes of bugs before a program runs.

This subchapter places Rust in its historical and practical context. Later subchapters install the toolchain, use Cargo, and establish a daily workflow. The language details begin in Chapter 01. The purpose here is to understand what Rust is for, why it is designed as it is, and where it is used.

## Core theory

### History

Rust began as a personal project by Graydon Hoare in 2006. Mozilla started sponsoring the work in 2009. The language was announced publicly in 2010. Rust 1.0, the first stable release, shipped in 2015.

Stability is part of the language contract. After 1.0, Rust uses editions to introduce changes that would otherwise be incompatible, while keeping existing code compiling. The current stable toolchain, package manager, formatter, linter, and documentation tools are maintained by the Rust project. The Rust Foundation supports the project’s infrastructure and trademarks.

### Philosophy

Rust is built around a small set of design goals:

- **Performance.** Rust compiles to native code. It has no garbage collector and no required language runtime. Abstractions are intended to have zero cost: a higher-level construct compiles down to code comparable to a careful low-level implementation.
- **Reliability.** The type system and ownership model enforce memory safety and thread safety at compile time. Many bugs that appear at runtime in other languages are rejected while the program is being built.
- **Productivity.** The ecosystem includes Cargo, rustfmt, Clippy, rust-analyzer, rustdoc, and a compiler that explains many of its errors.

These goals are held together by a consistent rule: the compiler is the gatekeeper. If a program violates ownership, type, or thread-safety rules, it does not compile. The programmer works with those diagnostics instead of discovering the same class of bug later in tests or production.

Rust does not try to be the smallest language. It tries to remove the old trade-off between low-level control and high-level safety.

### Where Rust sits among other languages

Rust is often compared with C, C++, Go, and Python because those languages occupy nearby parts of the same design space.

| Language | Typical strengths | Typical cost |
|---|---|---|
| C | Direct hardware and ABI control, tiny runtime | Manual memory management, undefined behavior |
| C++ | Zero-cost abstractions, large systems ecosystem | Complexity, undefined behavior, uneven defaults |
| Go | Simple concurrency, fast compilation, easy deployment | Garbage collector, less control over layout and allocation |
| Python | Fast to write, large data and scripting ecosystem | Interpreter overhead, runtime type errors, GIL constraints |
| Rust | Native performance, compile-time safety, modern tooling | Steeper learning curve, stricter compiler |

Rust is a good fit when a program needs predictable performance, low resource use, and strong correctness guarantees. Python remains a strong fit for exploration, glue, and many data workflows. The two are often used together: Python at the boundary, Rust on the hot path or in the long-lived system.

### Use cases

Rust is used in production for:

- Command-line tools and developer infrastructure
- Network services and proxies
- Embedded and operating-system components
- WebAssembly modules
- Browsers, databases, and storage engines
- Data processing, parsing, and high-throughput pipelines

This curriculum uses Rust to build [`rs-runframe`](https://github.com/romanmurzac/rs-runframe), a data processing and execution project. That project needs the same properties as other serious Rust systems: clear ownership, explicit errors, predictable performance, and a maintainable package structure.

### The ecosystem around the language

The language is only one part of working in Rust. The surrounding ecosystem includes:

- **rustup**, which installs and manages toolchains
- **Cargo**, which builds packages, runs tests, and manages dependencies
- **crates.io**, the public package registry
- **docs.rs**, which publishes crate documentation
- **rustfmt**, **Clippy**, **rust-analyzer**, and **rustdoc**, which format, lint, edit, and document code
- The standard library, which provides core types, collections, I/O, concurrency, and networking primitives

A professional Rust workflow uses these tools together. The rest of Chapter 00 introduces them one at a time.

## Syntax and semantics

This subchapter does not teach Rust syntax in depth. Two facts still matter before the language chapters begin.

First, Rust is a compiled language. Source code is translated by `rustc` into a native binary or library. Cargo usually invokes the compiler; the compiler remains the authority on whether the program is valid.

Second, a Rust program has a single entry point in a binary crate: `main`.

```rust
fn main() {
    println!("Hello, world!");
}
```

`fn` declares a function. `main` is the entry point. `println!` is a macro that writes a line to standard output. The compiler checks this program before it can run. If the source is invalid, no binary is produced.

That compile-then-run model is the normal Rust development loop. Chapter 00 later turns it into a repeatable workflow with Cargo.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) is the smallest complete Rust program.
- [`02-progressive.rs`](examples/02-progressive.rs) shows that a compiled program can take input and produce output.
- [`03-engineering.rs`](examples/03-engineering.rs) sketches a small command-line shape similar to tools used later in the project.

Read the theory first, then compile and run each example. Change the source, recompile, and observe whether the compiler accepts the program.

## Common mistakes

- **Treating Rust as an interpreted language.** A failed compile is the normal way to discover a contract violation. The program is not supposed to start and then fail later for those errors.
- **Expecting a garbage collector.** Values are destroyed when their owner goes out of scope. Ownership is taught in Chapter 02; the important point now is that Rust does not pause to collect unused memory.
- **Assuming Rust is only for operating systems.** CLI tools, services, and data systems are ordinary Rust use cases.
- **Skipping the ecosystem.** Knowing syntax without Cargo, rustfmt, Clippy, and rustdoc is not a complete Rust workflow.
- **Using AI output as a substitute for understanding.** Generated code still has to satisfy the compiler and the design. The language has to be known well enough to judge that result.

## Engineering applications

The ecosystem choices show up immediately in real work:

- A service is compiled once and deployed as a native binary.
- A library is published as a crate and consumed through Cargo.
- A team relies on rustfmt and Clippy so reviews focus on design rather than formatting or common mistakes.
- A data pipeline uses Rust where throughput, memory use, or correctness at the boundary matter.

`rs-runframe` follows that engineering model. It is a compiled Rust project, built and tested with Cargo, and expected to remain understandable as it grows.

## Summary

- Rust is a compiled systems language aimed at performance, reliability, and productivity.
- The compiler enforces the language rules before a program runs.
- Rust occupies a space near C, C++, Go, and Python, with different trade-offs.
- The practical ecosystem includes rustup, Cargo, crates.io, and the standard development tools.
- Chapter 00 continues with the toolchain, Cargo, project structure, and daily workflow.
