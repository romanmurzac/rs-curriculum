# Curriculum

This document is the single source of truth for the `rs-curriculum` learning path. It defines the chapter sequence, chapter-level learning outcomes, subchapter identifiers, and the scope of each subchapter.

Theory, examples, project explanations, and implementation instructions live in the chapter directories. Chapter `README.md` files navigate that material. They do not restate this curriculum.

Learning outcomes are defined at chapter level only.

## How to read this curriculum

- Chapters are numbered `00` through `10` and are meant to be followed in order.
- Subchapters use identifiers such as `03.07`.
- Each chapter lists its learning outcomes and subchapters.
- A subchapter description names the topics that belong there. It is not the lesson.
- Stable Rust is the default. Nightly-only topics are marked when they appear.
- The practice project is [`rs-runframe`](https://github.com/romanmurzac/rs-runframe). A subchapter that can add something to the project produces at least one version tag. A subchapter can produce several tags when one lesson needs more than one checkpoint. A skip is an exception, used only when the subchapter cannot introduce anything new to the project.

## Chapter index

| Chapter | Subject | Directory |
|---|---|---|
| 00 | [Foundations and environment](#chapter-00--foundations-and-environment) | [`chapters/00-foundations`](chapters/00-foundations/) |
| 01 | [Language fundamentals](#chapter-01--language-fundamentals) | [`chapters/01-language-fundamentals`](chapters/01-language-fundamentals/) |
| 02 | [Ownership and memory](#chapter-02--ownership-and-memory) | [`chapters/02-ownership-and-memory`](chapters/02-ownership-and-memory/) |
| 03 | [Types, traits, and error handling](#chapter-03--types-traits-and-error-handling) | [`chapters/03-types-traits-and-error-handling`](chapters/03-types-traits-and-error-handling/) |
| 04 | [Standard library and idiomatic Rust](#chapter-04--standard-library-and-idiomatic-rust) | [`chapters/04-standard-library-and-idiomatic-rust`](chapters/04-standard-library-and-idiomatic-rust/) |
| 05 | [Abstractions and type-level design](#chapter-05--abstractions-and-type-level-design) | [`chapters/05-abstractions-and-type-level-design`](chapters/05-abstractions-and-type-level-design/) |
| 06 | [Concurrency and asynchronous programming](#chapter-06--concurrency-and-asynchronous-programming) | [`chapters/06-concurrency-and-async`](chapters/06-concurrency-and-async/) |
| 07 | [Systems programming, unsafe Rust and FFI](#chapter-07--systems-programming-unsafe-rust-and-ffi) | [`chapters/07-systems-unsafe-and-ffi`](chapters/07-systems-unsafe-and-ffi/) |
| 08 | [Data engineering and processing](#chapter-08--data-engineering-and-processing) | [`chapters/08-data-engineering`](chapters/08-data-engineering/) |
| 09 | [Production Rust engineering](#chapter-09--production-rust-engineering) | [`chapters/09-production-rust`](chapters/09-production-rust/) |
| 10 | [Runtimes and distributed systems](#chapter-10--runtimes-and-distributed-systems) | [`chapters/10-runtimes-and-distributed-systems`](chapters/10-runtimes-and-distributed-systems/) |

## Chapter 00 - Foundations and environment

**Directory:** [`chapters/00-foundations`](chapters/00-foundations/)

**Learning outcomes:**

- Explain what Rust is for and how its ecosystem is organized.
- Install and manage a reproducible Rust toolchain.
- Create, build, test, and document a Cargo package.
- Use the standard local development tools and workflow.

**Project note:** Chapter 00 starts from the untagged repository. Each subchapter produces `v0.1.0` through `v0.8.0`. 00.08 produces `v0.8.0`, a clean initialized runnable workspace. Chapter 01 starts from that tag.

| ID | Subchapter | Scope |
|---|---|---|
| 00.01 | Rust ecosystem | Rust history, philosophy, use cases. |
| 00.02 | Toolchain | rustup installation and updates, components, targets, `rust-toolchain.toml`, stable/beta/nightly, editions, MSRV, and `rust-version`. |
| 00.03 | Cargo | Cargo versus rustc, packages, crates, dependencies, `Cargo.toml`, `Cargo.lock`, and crates.io as a consumer. |
| 00.04 | Project structure | Source layout, binaries, libraries, examples, tests, modules overview, and workspaces overview. |
| 00.05 | Development tools | rustfmt, Clippy lint groups, rust-analyzer, rustfix, local documentation, and debugger orientation. |
| 00.06 | Compilation | Compilation pipeline overview, compiler diagnostics, and debug versus release profiles. |
| 00.07 | Documentation | rustdoc, documentation comments, standard library documentation, and a doctest overview. |
| 00.08 | Development workflow | Build, check, test, run, format, and lint as a daily loop. |

---

## Chapter 01 - Language fundamentals

**Directory:** [`chapters/01-language-fundamentals`](chapters/01-language-fundamentals/)

**Learning outcomes:**

- Read and write basic Rust syntax with confidence.
- Use variables, types, operators, control flow, and functions correctly.
- Work with strings, collections, and modules at an introductory level.
- Decompose a small Rust program into crates and modules.

**Project note:** Chapter 01 starts from `v0.8.0`. Each subchapter produces `v1.1.0` through `v1.12.0`. 01.12 produces `v1.12.0`. Chapter 02 starts from that tag.

| ID | Subchapter | Scope |
|---|---|---|
| 01.01 | Language syntax | Statements, expressions, blocks, comments, formatting, keywords overview, formatted printing, `Display`, and `Debug`. |
| 01.02 | Variables | Bindings, mutability, shadowing, constants, static variables, type inference, and the inferred type `_`. |
| 01.03 | Primitive types | Integers, floats, booleans, characters, integer overflow, wrapping, saturating and checked arithmetic, casting, and numeric conversions. |
| 01.04 | Compound types | Tuples, arrays, slices, ranges, and range types. |
| 01.05 | Strings | `str`, `String`, string literals, UTF-8, string operations, raw strings, byte strings, and raw identifiers. |
| 01.06 | Operators | Arithmetic, comparison, logical, bitwise, and assignment operators. |
| 01.07 | Control flow | `if`, `else`, loops, `while`, `for`, loop labels, `break`, `continue`, returning values from `loop`, `if let`, `while let`, `let-else`, and `match` as expressions. |
| 01.08 | Functions | Parameters, return types, expressions, and early returns. |
| 01.09 | Pattern matching introduction | Basic patterns, destructuring, and `match`. |
| 01.10 | Collections introduction | `Vec`, `HashMap`, `HashSet`, and common operations. |
| 01.11 | Modules introduction | Files, visibility, paths, `use`, and `pub`. |
| 01.12 | Crate and module decomposition | Splitting a Rust program across crates and modules, with clear ownership of responsibilities. |

---

## Chapter 02 - Ownership and memory

**Directory:** [`chapters/02-ownership-and-memory`](chapters/02-ownership-and-memory/)

**Learning outcomes:**

- Reason about stack, heap, ownership, borrowing, and lifetimes.
- Recognize moves, copies, clones, partial moves, and dangling references.
- Design APIs that make ownership and borrowing explicit.
- Use introductory smart pointers and deterministic destruction.

| ID | Subchapter | Scope |
|---|---|---|
| 02.01 | Memory fundamentals | Stack, heap, allocation, deallocation, and memory layout. |
| 02.02 | Ownership | Ownership rules, move semantics, scope, drop, partial moves, and moved-out fields. |
| 02.03 | Copy and Clone | Copy semantics, cloning, and implicit versus explicit copying. |
| 02.04 | Borrowing | References, immutable borrowing, mutable borrowing, reborrowing, and `ref` / `ref mut` patterns. |
| 02.05 | Borrowing rules | Aliasing, mutability, exclusive access, non-lexical lifetimes, and dangling references. |
| 02.06 | Slices | String slices, array slices, and borrowed views. |
| 02.07 | Lifetimes | Lifetime annotations, lifetime elision, lifetime relationships, and `'static`. |
| 02.08 | Struct ownership | Owned and borrowed fields, self-referential design challenges, and a preview of `HashMap` ownership and entry APIs. |
| 02.09 | Lifetime design | Struct lifetimes, function lifetimes, and multiple references. |
| 02.10 | Smart pointers introduction | `Box`, `Rc`, `Arc`, `RefCell`, and `Cell`. |
| 02.11 | Destruction | The `Drop` trait, RAII, resource management, and drop order. |
| 02.12 | Memory model in practice | Ownership-driven API design and allocation behavior. |

---

## Chapter 03 - Types, traits, and error handling

**Directory:** [`chapters/03-types-traits-and-error-handling`](chapters/03-types-traits-and-error-handling/)

**Learning outcomes:**

- Model domain entities with structs and enums.
- Handle all relevant states with pattern matching, `Option`, and `Result`.
- Design generic and trait-based interfaces.
- Create meaningful custom error types.
- Use conversions and newtypes to enforce domain constraints.
- Design idiomatic, type-safe Rust APIs.

Trait objects, static versus dynamic dispatch, and procedural macros are introduced here only as far as needed. Chapter 05 treats them in depth.

| ID | Subchapter | Scope |
|---|---|---|
| 03.01 | Structs and data modeling | Named-field, tuple, and unit structs, methods, `impl` blocks, associated functions, visibility, and encapsulation. |
| 03.02 | Enums and algebraic data types | Variants, data-carrying enums, nested enums, discriminants, and product and sum types. |
| 03.03 | Pattern matching | Exhaustive `match`, guards, destructuring, `if let`, `let-else`, `while let`, and `matches!`. |
| 03.04 | Option | Optional values, `Some`, `None`, combinators, and representing absence without null. |
| 03.05 | Result and error handling | Recoverable and unrecoverable errors, `?`, `panic!`, `unwrap`, `expect`, and conversion between `Option` and `Result`. |
| 03.06 | Custom error types | Domain errors, `Display`, `Debug`, `std::error::Error`, `Box<dyn Error>`, wrapping, source chains, and conversion with `From`. |
| 03.07 | Generics | Generic functions, structs, enums, methods, inference, monomorphization, and generic defaults. |
| 03.08 | Traits | Trait definitions and implementations, default methods, associated items, blanket implementations, orphan rules, coherence, and derive. |
| 03.09 | Trait bounds and abstraction | Bounds, `where` clauses, `impl Trait`, a first look at `dyn Trait`, and static versus dynamic abstraction. |
| 03.10 | Type conversions | `From`, `Into`, `TryFrom`, `TryInto`, `AsRef`, `AsMut`, `Borrow`, `ToOwned`, `FromStr`, and explicit versus implicit conversion. |
| 03.11 | Type aliases and newtypes | Aliases, the newtype pattern, and domain-specific types. |
| 03.12 | Type mechanics | `Sized`, `?Sized`, dynamically sized types, fat pointers, `str`, `[T]`, the never type `!`, and the unit type `()`. |
| 03.13 | Rust API and domain modeling | Public interfaces, invariants, making invalid states unrepresentable, and errors as part of API contracts. |

---

## Chapter 04 - Standard library and idiomatic Rust

**Directory:** [`chapters/04-standard-library-and-idiomatic-rust`](chapters/04-standard-library-and-idiomatic-rust/)

**Learning outcomes:**

- Use the standard library's core collections and abstractions idiomatically.
- Write iterator and closure-based code that respects ownership.
- Organize crates, modules, macros, and attributes in a real package.
- Apply common standard traits and memory utilities in everyday Rust.

`HashMap` ownership and entry APIs are previewed in Chapter 02 and treated fully here.

| ID | Subchapter | Scope |
|---|---|---|
| 04.01 | Collections in depth | `Vec`, `VecDeque`, `LinkedList`, `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet`, `BinaryHeap`, custom `Hash`/`Eq` keys, `Cow`, and `HashMap` entry APIs. |
| 04.02 | Iterators | The `Iterator` trait, lazy evaluation, adapters, consumers, `iter`, `iter_mut`, and `into_iter`. |
| 04.03 | Closures | Closure syntax, capture modes, `Fn`, `FnMut`, `FnOnce`, function pointers, and returning closures. |
| 04.04 | Functional patterns | `map`, `filter`, `fold`, `collect`, collecting into `Result`, `flat_map`, and chaining. |
| 04.05 | Smart pointers in depth | `Box`, `Rc`, `Arc`, `RefCell`, `Cell`, `Weak`, and `Rc` cycles. |
| 04.06 | Interior mutability | Runtime borrowing and shared mutable state. |
| 04.07 | Deref and Drop | `Deref` coercion, resource cleanup, custom destruction, and `std::mem::{take, replace, swap}`. |
| 04.08 | Modules and packages | Module hierarchy, visibility, `pub use` re-exports, crate organization, workspaces, and path dependencies. |
| 04.09 | Macros introduction | Declarative macros, `macro_rules!`, fragment specifiers, repetition, and hygiene. |
| 04.10 | Attributes | Derive, conditional compilation, and compiler attributes. |
| 04.11 | Standard library essentials | `Path`, `File`, `String`, `Vec`, `HashMap`, time, and formatting. |
| 04.12 | Idiomatic Rust | API conventions, readability, composition, zero-cost abstractions, and `Display`, `Default`, `PartialEq`/`Eq`, `PartialOrd`/`Ord`. |

---

## Chapter 05 - Abstractions and type-level design

**Directory:** [`chapters/05-abstractions-and-type-level-design`](chapters/05-abstractions-and-type-level-design/)

**Learning outcomes:**

- Choose between static and dynamic dispatch with a clear understanding of the trade-offs.
- Design reusable trait and generic APIs.
- Use type-level techniques such as newtype markers, const generics, and pinning where they are justified.
- Write procedural macros and extensible public interfaces.

| ID | Subchapter | Scope |
|---|---|---|
| 05.01 | Static and dynamic dispatch | Monomorphization, trait objects, and `dyn`. |
| 05.02 | Trait design | Supertraits, associated types, associated constants, and fully qualified syntax for overlapping traits. |
| 05.03 | Trait objects | Dyn compatibility, dynamic interfaces, and fat pointers. |
| 05.04 | Generics in depth | Higher-ranked trait bounds, generic constraints, default generic parameters, and `impl Trait` in argument and return position. |
| 05.05 | Lifetimes in depth | Higher-ranked lifetimes and lifetime relationships in APIs. |
| 05.06 | Generic associated types | GATs and their use in trait APIs. |
| 05.07 | Const generics | Compile-time parameters and const expressions. |
| 05.08 | Type-level programming | `PhantomData`, marker types, and the type-state pattern. |
| 05.09 | Coercions, subtyping, and variance | `Deref` coercion, unsizing, coercion rules, subtyping, and variance. |
| 05.10 | Pin and Unpin | Pinning guarantees and self-referential structures. |
| 05.11 | Procedural macros | Derive macros, attribute macros, and function-like procedural macros. |
| 05.12 | API design | Extensible interfaces, generic APIs, abstraction trade-offs, and operator overloading through `std::ops`. |
| 05.13 | Type system limits and auto traits | Orphan rules, coherence, specialization limits, and auto traits: `Sized`, `Send`, `Sync`, `Unpin`, and `UnwindSafe`. |

---

## Chapter 06 - Concurrency and asynchronous programming

**Directory:** [`chapters/06-concurrency-and-async`](chapters/06-concurrency-and-async/)

**Learning outcomes:**

- Write thread-based concurrent Rust with shared state and message passing.
- Explain `Send`, `Sync`, and the main synchronization primitives.
- Build asynchronous programs with futures, runtimes, and cancellation.
- Recognize blocking, backpressure, and scheduling costs.

Streams are introduced here and deepened in Chapter 10.

| ID | Subchapter | Scope |
|---|---|---|
| 06.01 | Concurrency fundamentals | Concurrency, parallelism, and execution models. |
| 06.02 | Threads | Thread creation, joining, scoped threads, and `Send + 'static` bounds on spawned work. |
| 06.03 | Shared state | `Mutex`, `RwLock`, `Arc`, poisoning, `Condvar`, `Barrier`, `Once`, `OnceLock`/`LazyLock`, and thread-local storage. |
| 06.04 | Message passing | Channels, `mpsc`, `mpmc`, and synchronization through messages. |
| 06.05 | Atomics | Atomic types, memory ordering, and compare-and-swap. |
| 06.06 | Send and Sync | Thread-safety traits and their implications. |
| 06.07 | Concurrency patterns | Producer-consumer, thread pools, and work queues. |
| 06.08 | Async fundamentals | Futures, `async`, `await`, polling, `async` closures, and `async fn` in traits. |
| 06.09 | Async runtimes | Runtime architecture, Tokio, task scheduling, timers, `JoinSet`, and task abort. |
| 06.10 | Async I/O | Async files, networking, streams, and signal handling. |
| 06.11 | Async synchronization | Async `Mutex`, `RwLock`, channels, and semaphores. |
| 06.12 | Cancellation | Cancellation safety, graceful shutdown, `join!`, `select!`, timeouts, and racing futures. |
| 06.13 | Backpressure | Bounded queues, flow control, and buffering. |
| 06.14 | Async error handling | Error propagation, task failures, `JoinHandle`, and async `Drop` as a current limitation. |
| 06.15 | Async architecture | Structured concurrency concepts and task supervision. |
| 06.16 | Performance | Contention, scheduling overhead, blocking versus async, `spawn_blocking`, and cooperative yielding. |

---

## Chapter 07 - Systems programming, unsafe Rust and FFI

**Directory:** [`chapters/07-systems-unsafe-and-ffi`](chapters/07-systems-unsafe-and-ffi/)

**Learning outcomes:**

- Use Rust for filesystem, process, networking, and configuration work.
- Explain when unsafe Rust is justified and how to uphold safety invariants.
- Call and expose C interfaces without breaking ownership or panic rules.
- Reason about layout, allocation, and platform-specific APIs.

| ID | Subchapter | Scope |
|---|---|---|
| 07.01 | Operating system fundamentals | Processes, threads, file descriptors, and system calls. |
| 07.02 | Filesystem | Paths, files, directories, and metadata. |
| 07.03 | Buffered I/O | Readers, writers, buffering, seeking, stdin, stdout, stderr, and redirecting errors to stderr. |
| 07.04 | Serialization | Serde, JSON, YAML, TOML, and binary formats. |
| 07.05 | Networking | TCP, UDP, sockets, and HTTP fundamentals. |
| 07.06 | Process management | Child processes, commands, and environment variables. |
| 07.07 | Inter-process communication | Pipes, stdin/stdout, and IPC concepts. |
| 07.08 | Environment and configuration | CLI arguments, environment variables, and configuration. |
| 07.09 | Unsafe Rust | Unsafe blocks, raw pointers, safety invariants, the five unsafe superpowers, mutable statics, unions, Miri, `MaybeUninit`, `NonNull`, transmute, and type punning. |
| 07.10 | FFI | C interoperability, calling conventions, ABI, `CString`/`CStr`, callbacks, `build.rs` linking, unwinding, `catch_unwind`, and panic across FFI. |
| 07.11 | Memory and allocation | Allocators, layout, alignment, manual allocation, `repr(C)`, `repr(transparent)`, packed layouts, and aligned layouts. |
| 07.12 | OS-specific programming | Platform abstractions, conditional compilation, and `std::os` platform extensions. |

---

## Chapter 08 - Data engineering and processing

**Directory:** [`chapters/08-data-engineering`](chapters/08-data-engineering/)

**Learning outcomes:**

- Represent and process batch and streaming data in Rust.
- Use Arrow, Polars, Parquet, CSV, and database interfaces for real workloads.
- Integrate external APIs where the architecture requires it.
- Design connectors, validation, and execution around data quality and performance.

This chapter covers ecosystem and product concerns. Language topics already taught earlier are applied here rather than retaught.

| ID | Subchapter | Scope |
|---|---|---|
| 08.01 | Data processing fundamentals | Batch, streaming, records, datasets, and partitions. |
| 08.02 | Data representations | Row-oriented and column-oriented data, and memory layouts. |
| 08.03 | Apache Arrow | Arrays, buffers, schemas, and record batches. |
| 08.04 | Polars | DataFrames, expressions, lazy execution, and query optimization. |
| 08.05 | Parquet | Columnar storage, compression, metadata, and row groups. |
| 08.06 | CSV and structured formats | Parsing, schema inference, and type conversion. |
| 08.07 | Database integration | SQL drivers, connection management, and transactions. |
| 08.08 | Database abstractions | Query execution, cursors, and pooling. |
| 08.09 | API and external data | REST, pagination, rate limits, and retries. |
| 08.10 | Streaming data | Streams, windows, buffering, and checkpoints. |
| 08.11 | Data serialization | Avro, Protobuf, Arrow IPC, and format trade-offs. |
| 08.12 | Python integration | PyO3, Python bindings, and interoperability. |
| 08.13 | Data processing performance | Memory efficiency, zero-copy, and parallel processing. |
| 08.14 | Data quality | Validation, schema evolution, and null handling. |
| 08.15 | Data architecture | Extract-transform-load, execution engines, and connectors. |

---

## Chapter 09 - Production Rust engineering

**Directory:** [`chapters/09-production-rust`](chapters/09-production-rust/)

**Learning outcomes:**

- Test, benchmark, profile, and observe Rust software.
- Manage configuration, dependencies, security, and compatibility.
- Operate a Rust service with reproducible builds and quality gates.
- Document and evolve a production codebase.
- Publish a library crate to crates.io.

Publishing is part of the curriculum. It is not an `rs-runframe` requirement.

| ID | Subchapter | Scope |
|---|---|---|
| 09.01 | Testing fundamentals | Unit tests, integration tests, documentation tests, compile-fail tests, and `trybuild`. |
| 09.02 | Testing in depth | Property-based testing, snapshot testing, and fuzz testing. |
| 09.03 | Test architecture | Fixtures, mocks, test doubles, and isolation. |
| 09.04 | Benchmarking | Criterion, microbenchmarks, and performance baselines. |
| 09.05 | Profiling | CPU, memory, allocation, flamegraphs, `cargo llvm-cov` or equivalent coverage, and a sanitizers overview. |
| 09.06 | Observability | Logging, tracing, metrics, and OpenTelemetry. |
| 09.07 | Configuration management | Configuration layering, validation, and secrets. |
| 09.08 | Security | Dependency auditing, `cargo audit` / `cargo deny`, supply-chain security, and threat modeling. |
| 09.09 | Dependency management | Cargo features, feature unification, resolver versions, workspace dependencies, versioning, `cargo tree`, vendoring, `[patch]`, and build scripts. |
| 09.10 | CI/CD | Reproducible builds, automated quality gates, and releases. |
| 09.11 | Documentation | API documentation, architecture documentation, and ADRs. |
| 09.12 | Compatibility | Semantic versioning, API evolution, deprecation, MSRV policy, and `cargo public-api` or equivalent API review. |
| 09.13 | Performance engineering | Benchmark-driven optimization and regression detection. |
| 09.14 | Production operations | Graceful shutdown, resource limits, and health checks. |
| 09.15 | Cross-platform delivery | Targets, cross-compilation, and packaging. |
| 09.16 | Publishing crates | crates.io accounts and tokens, package metadata, `cargo package`, `cargo publish`, versioning a published crate, yanking, and docs.rs. |

---

## Chapter 10 - Runtimes and distributed systems

**Directory:** [`chapters/10-runtimes-and-distributed-systems`](chapters/10-runtimes-and-distributed-systems/)

**Learning outcomes:**

- Explain compiler, memory-model, and runtime internals at a working professional depth.
- Design sound unsafe abstractions.
- Reason about distributed execution, failure, and durable state.
- Evaluate plugin, streaming, and large-scale performance architecture.

Inline assembly is optional further reading. Portable SIMD remains unstable and is marked as such if mentioned. Variance is recapped here only if Chapter 05 left a gap.

| ID | Subchapter | Scope |
|---|---|---|
| 10.01 | Compiler internals | Compilation stages, MIR, LLVM overview, const evaluation beyond const generics, and a short `no_std`, `no_main`, panic-handler, and custom-allocator orientation. |
| 10.02 | Memory model | Aliasing, provenance, undefined behavior, stacked borrows / tree borrows, and Pin projection. |
| 10.03 | Unsafe abstractions | Safety contracts, soundness, and encapsulating unsafe code. |
| 10.04 | Concurrency internals | Lock-free algorithms, atomics, and memory reclamation. |
| 10.05 | Runtime internals | Executors, schedulers, and task wakers. |
| 10.06 | Distributed systems fundamentals | Nodes, communication, and failure models. |
| 10.07 | Distributed messaging | Message brokers, delivery guarantees, and ordering. |
| 10.08 | Distributed state | Replication, consistency, and coordination. |
| 10.09 | Fault tolerance | Retries, idempotency, recovery, and circuit breakers. |
| 10.10 | Distributed execution | Workers, task dispatch, and resource placement. |
| 10.11 | Checkpointing | Durable execution state, recovery, and replay. |
| 10.12 | Streaming architecture | Event time, watermarks, and stateful processing. |
| 10.13 | Plugin architecture | Dynamic extensions, process isolation, and protocols. |
| 10.14 | Performance at scale | NUMA, cache locality, memory bandwidth, `std::arch`, and architecture-specific SIMD. |
| 10.15 | System architecture | Execution engines, control planes, and distributed runtimes. |

---

## Sequence and dependencies

The intended path is Chapter 00 through Chapter 10, in order.

Notable cross-chapter boundaries:

- Chapter 01 introduces patterns, collections, and modules. Chapters 03 and 04 deepen them.
- Chapter 02 previews `HashMap` ownership. Chapter 04 covers collections fully.
- Chapter 03 introduces traits, `impl Trait`, and `dyn Trait`. Chapter 05 covers dispatch, trait objects, and procedural macros in depth.
- Chapter 06 introduces streams. Chapter 10 covers streaming architecture.
- Chapter 07 covers unsafe Rust and FFI. Chapter 10 covers soundness and runtime internals.
- Chapter 09 applies engineering practice to everything built before it.

Project version tags are recorded in each chapter's `project-mapping.md`. A subchapter that changes `rs-runframe` produces at least one version tag, and it can produce several tags. A skip is recorded only when the subchapter cannot introduce a project change.
