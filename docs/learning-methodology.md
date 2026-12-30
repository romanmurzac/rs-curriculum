# Learning methodology

This document defines how every concept in `rs-curriculum` is taught and how the learner is expected to work through it.

The curriculum structure is defined in [CURRICULUM.md](../CURRICULUM.md). Directory layout and file templates are defined in [curriculum-structure.md](curriculum-structure.md).

## Purpose of the method

Proficiency in Rust requires effort. Before AI can be used well, the learner needs to know the language: its concepts, rules, and trade-offs.

Learning remains old school. Study the concepts, then apply them in a real project. The project is [`rs-runframe`](https://github.com/romanmurzac/rs-runframe).

The goal is understanding deep enough to design, implement, maintain, and evolve reliable Rust software.

## Principles

- **Depth over speed.** Understand a concept before moving on.
- **Rust first.** Teach Rust semantics, compiler behavior, idioms, and ecosystem practice. Use computer-science background only when it is required to understand Rust.
- **Stable Rust by default.** Nightly-only topics are marked when they appear.
- **Learn by building.** The project is the practice. Disconnected exercises and coding challenges are out of scope.
- **Independent implementation.** Project instructions describe what to build. The learner writes the code.
- **Engineering quality.** Treat `rs-runframe` as real software: correctness, maintainability, performance, and reliability.
- **Progressive complexity.** Introduce a concept only after the knowledge required to understand it.

## Four-part subchapter flow

Every subchapter follows the same order:

1. **Theory** - Rust concepts, semantics, compiler behavior, constraints, and why the language works this way.
2. **Examples** - Focused, independent programs that demonstrate the concepts without requiring the project first.
3. **Explanations** - Where relevant, how those concepts appear in existing `rs-runframe` code, including design decisions and trade-offs.
4. **Implementation** - Where relevant, instructions for the learner to change the project independently.

Explanations and implementation stay separate. Explanations describe existing code. Implementation says what to build.

Not every subchapter needs explanations or implementation. Theory-only topics still belong in the curriculum.

## How to study a subchapter

1. Read the theory until the concept is clear.
2. Run the examples, then change them and observe the compiler and runtime behavior.
3. Read the explanations when they exist.
4. Implement the assigned project work when it exists.
5. Struggle to make it work, then make it work.
6. Validate the result against the stated requirements and acceptance criteria.
7. Continue only when the concept is understood and the applicable project work is complete.

The curriculum is self-paced. Progress is measured by understanding and demonstrated ability.

Checking out the next `rs-runframe` tag is a way to compare results after implementation. It is not a substitute for writing the code.

## Theory

Theory explains the language itself: what the concept is, how it works, what the compiler enforces, and why Rust is designed this way.

Theory stays specific to the subchapter. Chapter-level learning outcomes live only in `CURRICULUM.md`.

A theory page may omit a section when it genuinely does not apply.

## Examples

Examples are small, focused, and independently understandable.

They demonstrate language features. They do not contain the project solution.

Where applicable, a subchapter includes three kinds of examples:

- **Minimal:** one language feature.
- **Progressive:** the concept combined with material already learned.
- **Engineering:** a realistic use case that may resemble project ideas, without requiring the learner to understand project code first.

Example files are named `01-minimal`, `02-progressive`, and `03-engineering`, with the extension required by the example.

## Explanations

Explanations are used only when existing `rs-runframe` code is relevant.

They connect a Rust concept to a real design decision, walk through the tagged source, and discuss alternatives and trade-offs.

They link to the exact project tag and source files. They do not copy the implementation into this repository.

## Implementation

Implementation instructions are used only when the learner must change `rs-runframe`.

They define:

- Objective and expected behavior
- Functional requirements
- Technical constraints, including the Rust concepts that must be applied
- Quality requirements, tests, and validation
- Acceptance criteria
- Starting tag and expected resulting tag

The learner chooses names and internal design unless an interface is already part of the public contract.

Instructions do not include solution code, function signatures, or a prescribed internal design.
