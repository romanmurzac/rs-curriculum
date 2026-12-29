# External resources

This catalog lists ecosystem documentation, tools, and community resources used by `rs-curriculum`.

Official Rust documentation is cataloged in [official-documentation.md](official-documentation.md). Books are cataloged in [books.md](books.md). Source selection rules are defined in [docs/references-policy.md](../docs/references-policy.md).

These resources support the curriculum. They do not replace theory, examples, or independent project work.

Subchapter `references.md` files cite a specific page, module, or section from these sources.

## Ecosystem documentation

| Source | URL | Use in this curriculum |
|---|---|---|
| Tokio | [https://tokio.rs/](https://tokio.rs/) | Async runtime, tasks, I/O, timers, and synchronization in Chapter 06 |
| Serde | [https://serde.rs/](https://serde.rs/) | Serialization and deserialization in Chapter 07 |
| Apache Arrow Rust | [https://arrow.apache.org/rust/arrow/](https://arrow.apache.org/rust/arrow/) | Arrays, schemas, and record batches in Chapter 08 |
| Apache Parquet Rust | [https://arrow.apache.org/rust/parquet/](https://arrow.apache.org/rust/parquet/) | Columnar storage in Chapter 08 |
| Polars | [https://docs.pola.rs/](https://docs.pola.rs/) | DataFrames, lazy execution, and query optimization in Chapter 08 |
| PyO3 | [https://pyo3.rs/](https://pyo3.rs/) | Python integration in Chapter 08 |
| Criterion.rs | [https://bheisler.github.io/criterion.rs/book/](https://bheisler.github.io/criterion.rs/book/) | Benchmarking in Chapter 09 |
| tracing | [https://docs.rs/tracing/latest/tracing/](https://docs.rs/tracing/latest/tracing/) | Structured diagnostics and observability in Chapter 09 |

## Tools

| Source | URL | Use in this curriculum |
|---|---|---|
| Rust Playground | [https://play.rust-lang.org/](https://play.rust-lang.org/) | Running and sharing small language examples |
| rust-analyzer | [https://rust-analyzer.github.io/](https://rust-analyzer.github.io/) | Editor support introduced in Chapter 00 |
| Miri | [https://github.com/rust-lang/miri](https://github.com/rust-lang/miri) | Detecting undefined behavior in unsafe code |
| RustSec Advisory Database | [https://rustsec.org/](https://rustsec.org/) | Dependency advisories used with `cargo audit` |
| cargo-deny | [https://embarkstudios.github.io/cargo-deny/](https://embarkstudios.github.io/cargo-deny/) | License, ban, advisory, and source checks |

## Community resources

Community material is cited only when it clarifies a Rust behavior, tool, or trade-off more clearly than the official source.

| Source | URL | Use in this curriculum |
|---|---|---|
| Rust Users Forum | [https://users.rust-lang.org/](https://users.rust-lang.org/) | Clarifying compiler errors and language questions |
| The Rust Programming Language Forum | [https://internals.rust-lang.org/](https://internals.rust-lang.org/) | Language and ecosystem design discussion, not a lesson source |
| This Week in Rust | [https://this-week-in-rust.org/](https://this-week-in-rust.org/) | Optional ecosystem awareness |

## How citations from this catalog look

```text
Tokio, "Spawning"
https://tokio.rs/tokio/tutorial/spawning
Used for task creation introduced in 06.09.
```

Citations use the source title from this catalog, so they trace back here.
