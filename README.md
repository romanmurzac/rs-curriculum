# rs-curriculum

A comprehensive, project-based learning path for professional Rust, taught through the design and implementation of a real software system. Before you use AI, you need to know the language. Becoming proficient in it requires effort. Learning is still old school: learn the concepts and apply them in a real project. Here it is.

## Overview

This repository is a structured, self-paced curriculum for developing professional Rust engineering skills, from language fundamentals to advanced systems programming and production software development.

The curriculum combines in-depth theoretical explanations, practical Rust examples, and continuous application of the acquired knowledge in a substantial software project.

The learner progressively builds a real application and applies each language concept and engineering practice along the way.

The goal is to understand Rust deeply enough to design, implement, maintain, and evolve reliable and efficient software.

## Learning objectives

By completing this curriculum, the learner should be able to:

- Understand Rust's language semantics, type system, ownership model, and memory management.
- Write idiomatic, safe, efficient, and maintainable Rust code.
- Design reusable abstractions and well-structured software architectures.
- Work confidently with concurrency, asynchronous programming, and systems-level capabilities.
- Understand and apply advanced Rust features, including unsafe Rust and FFI.
- Build data-intensive applications using the Rust ecosystem.
- Develop, test, profile, debug, and optimize production-grade Rust software.
- Understand the trade-offs involved in engineering reliable and scalable Rust applications.

## Target audience

This curriculum is intended for individual self-learners who want to develop substantial Rust engineering proficiency.

It is suitable for developers who already have programming experience and are willing to invest in understanding the language deeply.

Prior experience with another programming language is expected. Familiarity with other programming languages, SQL, data processing, or backend development can be useful, but is not required.

The curriculum assumes no prior Rust knowledge.

## Learning approach

Each subchapter follows the same order:

1. **Theory** - Rust concepts, semantics, compiler behavior, constraints, and why the language works this way.
2. **Examples** - Focused, independent programs that demonstrate the concepts without requiring the main project first.
3. **Explanations** - An explanation of how those concepts appear in existing project code, including design decisions and trade-offs. The first project version has no earlier tagged source.
4. **Implementation** - Instructions for the learner to implement the corresponding project work independently.

Project instructions define expected behavior, requirements, constraints, and acceptance criteria. The learner writes the code.

A subchapter that can add something to the project produces at least one version tag. The change can be small. A subchapter can produce several tags when one lesson needs more than one checkpoint. A skip is an exception, used only when the subchapter cannot introduce anything new to the project. Further detail lives in the methodology and curriculum-structure documents under `docs/`.

## The practical project

The curriculum is accompanied by a separate software project: [`rs-runframe`](https://github.com/romanmurzac/rs-runframe), a general-purpose data processing and execution framework.

The project is designed to support the definition, execution, orchestration, and monitoring of workloads across different data sources, processing engines, and destinations.

Its scope includes data processing, computation, integrations, and other executable tasks. The project evolves progressively alongside the curriculum. A project-changing subchapter produces at least one version tag that the learning material can reference.

The two repositories have separate responsibilities:

- This repository owns the curriculum, explanations, examples, and implementation instructions.
- The project repository owns the source code, tests, architecture, and implementation documentation.

## Curriculum structure

The curriculum is organized into eleven progressive chapters:

| Chapter | Subject |
|---|---|
| 00 | Foundations and environment |
| 01 | Language fundamentals |
| 02 | Ownership and memory |
| 03 | Types, traits, and error handling |
| 04 | Standard library and idiomatic Rust |
| 05 | Abstractions and type-level design |
| 06 | Concurrency and asynchronous programming |
| 07 | Systems programming, unsafe Rust and FFI |
| 08 | Data engineering and processing |
| 09 | Production Rust engineering |
| 10 | Runtimes and distributed systems |

The complete curriculum, including all subchapters and chapter-level learning outcomes, is documented in [CURRICULUM.md](CURRICULUM.md).

## Repository organization

```text
rs-curriculum/
├── README.md
├── CURRICULUM.md
├── PROGRESS.md
├── CONTRIBUTING.md
├── LICENSE
├── docs/
├── chapters/
└── resources/
```

The repository separates the curriculum definition, learning methodology, project integration guidelines, and learning resources from the chapter content.

## How to use this curriculum

1. Follow the chapters in their intended order.
2. Study the theoretical material before moving to practical application.
3. Run and experiment with the provided examples.
4. Read the project explanations when a previous project version exists and the subchapter changes the project.
5. Implement the assigned project changes independently when the mapping assigns them.
6. Struggle to make it work, then make it work.
7. Validate the implementation against the specified requirements and acceptance criteria.
8. Continue to the next topic once the concepts are understood and the applicable project work is complete.

The curriculum is self-paced. Progress should be driven by understanding and demonstrated ability.

## Learning resources

The curriculum prioritizes official Rust documentation and established technical references.

Additional books, documentation, and learning resources are maintained in the [`resources/`](resources/) directory.

## Guiding principles

- **Depth over speed:** Understand concepts thoroughly rather than rushing through topics.
- **Rust-specific learning:** Focus on Rust language semantics, idioms, and ecosystem practices.
- **Learning by building:** Apply concepts in a continuously evolving software project.
- **Independent implementation:** Design and implement solutions without relying on provided project code.
- **Engineering quality:** Treat the practical project as real software, with attention to correctness, maintainability, performance, and reliability.
- **Progressive complexity:** Introduce advanced concepts only after establishing the knowledge required to understand them.

This curriculum is a long-term learning project. Its objective is to develop the knowledge and practical judgment required to engineer professional Rust software.

## License

This repository is released under the [MIT License](LICENSE).
