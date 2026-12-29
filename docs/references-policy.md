# References policy

This document defines how external material is selected and cited in `rs-curriculum`.

The catalog of approved sources lives in [`resources/`](../resources/). Each subchapter lists its own sources in `references.md`.

## Purpose

References support the lesson. They do not replace theory, examples, or independent project work.

The curriculum is written so the learner can study the concept here first, then use the cited sources for the original wording, specification detail, or further depth.

## Source priority

Use sources in this order:

1. Official Rust documentation
2. Official ecosystem documentation
3. Reputable books and established technical resources
4. Community articles and tutorials, when they add value that the higher-priority sources do not

Official Rust documentation includes:

- The Rust Programming Language
- The Rust Reference
- The Rustonomicon
- The Cargo Book
- The rustdoc book
- rustc, rustup, and Clippy documentation
- The standard library documentation
- The Edition Guide
- Asynchronous Programming in Rust

Official ecosystem documentation includes the primary documentation of crates and tools required by a chapter, such as Tokio, Serde, Arrow, or Polars, when that chapter reaches those topics.

## Selection rules

- Prefer stable Rust documentation. Mark nightly-only material when it is cited.
- Cite a source because it clarifies the current subchapter. Do not add links for completeness alone.
- Prefer a specific section, chapter, or module over a homepage.
- Use community material only when it explains a concrete Rust behavior, tool, or trade-off more clearly than the official source.
- Do not use a tutorial as the lesson. The curriculum owns the teaching sequence.
- Keep project implementation sources in `rs-runframe`. `project-explanation.md` links to tagged project source. It does not replace language references.

## Citation rules

Every authored subchapter has a `references.md` file.

Each entry includes:

- The source title
- The specific section, chapter, or module
- The URL
- A short note on why the source is listed

Use the same source names as the [`resources/`](../resources/) catalog, so a learner can move from a subchapter reference to the full catalog entry.

Broken, redirected, or outdated links are updated when the subchapter is revised.
