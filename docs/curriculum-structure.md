# Curriculum structure

This document defines the directory layout and file templates used throughout `rs-curriculum`.

Chapter sequence, learning outcomes, and subchapter scope live in [CURRICULUM.md](../CURRICULUM.md). How the learner studies that material is defined in [learning-methodology.md](learning-methodology.md).

Every chapter and every subchapter uses the same template. The only allowed variation is whether the optional project files exist.

## Repository layout

```text
rs-curriculum/
├── README.md
├── CURRICULUM.md
├── CONTRIBUTING.md
├── LICENSE
├── docs/
│   ├── learning-methodology.md
│   ├── curriculum-structure.md
│   ├── project-integration.md
│   ├── versioning-policy.md
│   └── references-policy.md
├── chapters/
│   ├── 00-foundations/
│   ├── 01-language-fundamentals/
│   ├── 02-ownership-and-memory/
│   ├── 03-types-traits-and-error-handling/
│   ├── 04-standard-library-and-idiomatic-rust/
│   ├── 05-abstractions-and-type-level-design/
│   ├── 06-concurrency-and-async/
│   ├── 07-systems-unsafe-and-ffi/
│   ├── 08-data-engineering/
│   ├── 09-production-rust/
│   └── 10-runtimes-and-distributed-systems/
└── resources/
    ├── official-documentation.md
    ├── books.md
    └── external-resources.md
```

Document ownership:

| Document | Owns |
|---|---|
| `README.md` | Repository identity, purpose, audience, and navigation |
| `CURRICULUM.md` | Chapter and subchapter structure, chapter-level learning outcomes |
| `docs/` | Methodology, structure, project integration, versioning, and reference rules |
| `chapters/` | Theory, examples, explanations, and implementation instructions |
| `resources/` | Official documentation, books, and external references |
| `CONTRIBUTING.md` | Rules for changing curriculum content |

Chapter descriptions are not repeated across `README.md`, `CURRICULUM.md`, and chapter READMEs.

## Chapter template

Every chapter directory follows this shape:

```text
chapters/02-ownership-and-memory/
├── README.md
├── project-mapping.md
├── 01-memory-fundamentals/
├── 02-ownership/
└── 03-copy-and-clone/
```

Chapter directory names match the directories listed in `CURRICULUM.md`.

Subchapter directory names use the two-digit subchapter number and a short slug, such as `01-memory-fundamentals` for `02.01`.

### Chapter `README.md`

A chapter README contains only navigation into that chapter's subchapters.

It does not restate chapter outcomes, subchapter scope, or theory.

### Chapter `project-mapping.md`

This file records, for every subchapter in the chapter, whether `rs-runframe` changes.

For each subchapter it states:

- The subchapter ID and title
- Whether the project changes
- The exact starting tag and resulting tag, when the project changes
- That the subchapter is skipped for project work, when it does not change the project

This file does not contain implementation instructions.

## Subchapter template

Every subchapter directory follows this shape:

```text
01-memory-fundamentals/
├── README.md
├── theory.md
├── examples/
├── references.md
├── project-explanation.md
└── project-implementation.md
```

Required files are `README.md`, `theory.md`, `examples/`, and `references.md`.

`project-explanation.md` is created only when existing `rs-runframe` code should be explained.

`project-implementation.md` is created only when the learner must change the project.

Empty placeholder project files are not created.

### Subchapter `README.md`

A subchapter README lists the files in that subchapter and the order in which to use them:

1. `theory.md`
2. `examples/`
3. `project-explanation.md`, when present
4. `project-implementation.md`, when present
5. `references.md`

It does not restate theory or curriculum scope.

### `theory.md`

There is one `theory.md` per subchapter, with concept-level sections inside it. Split the file only if a subchapter becomes too large.

Every `theory.md` uses this section order. A section may be omitted only when it genuinely does not apply.

1. Introduction: what the concept is and why Rust needs it
2. Core theory: language mechanics
3. Syntax and semantics: how it works, including compiler behavior
4. Code examples: pointers into `examples/`, with explanations
5. Common mistakes: typical misunderstandings and compiler errors
6. Engineering applications: where the concept matters in real software
7. Summary: key principles to retain

Chapter-level learning outcomes live only in `CURRICULUM.md`.

### `examples/`

Each `examples/` directory uses the same three example types, as applicable:

- Minimal: one language feature
- Progressive: the concept combined with previously learned material
- Engineering: a realistic use case that may resemble project ideas, without requiring the learner to understand project code first

Example files use numbered names so they sort in study order:

- `01-minimal.*`
- `02-progressive.*`
- `03-engineering.*`

Example files stay small, focused, and independently understandable. They contain no project solution code.

Each example is a runnable Rust program or a clearly marked snippet with the command needed to run it.

### `references.md`

This file lists the sources for that subchapter, preferably with specific sections rather than generic links.

Source selection follows [references-policy.md](references-policy.md).

### `project-explanation.md`

When present, this file is the Explanations step. It uses this section order:

1. Project context
2. Design decision
3. Rust application
4. Code walkthrough
5. Alternatives and trade-offs
6. Engineering considerations
7. Project reference: exact `rs-runframe` tag, crate, module, and source files

Link to the tagged source. Do not copy the implementation into `rs-curriculum`.

### `project-implementation.md`

When present, this file is the Implementation step. It uses this section order:

1. Objective and expected behavior
2. Functional requirements
3. Technical constraints, including the Rust concepts that must be applied
4. Quality requirements, tests, and validation
5. Acceptance criteria
6. Starting tag and expected resulting tag
7. Restrictions: learner chooses names; no solution code, signatures, or prescribed internal design unless an interface is already part of the public contract

Instructions describe responsibilities and behavior. The learner writes the code.

## Mapping methodology to files

| Learning step | File |
|---|---|
| Theory | `theory.md` |
| Examples | `examples/` |
| Explanations | `project-explanation.md`, when present |
| Implementation | `project-implementation.md`, when present |

Explanations and implementation are never merged into one file.
