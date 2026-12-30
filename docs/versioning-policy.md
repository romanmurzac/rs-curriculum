# Versioning policy

This document defines how `rs-runframe` tags relate to the curriculum.

How the learner uses those tags is defined in [project-integration.md](project-integration.md). Chapter mappings are recorded in each chapter's `project-mapping.md`.

## Purpose

Curriculum progression drives learning. Project evolution drives tags.

Every theoretical concept belongs in the curriculum. A project tag is created only when a subchapter produces a meaningful change in `rs-runframe`.

These tags are a learning-progress convention. They are not SemVer compatibility promises.

## Tag format

Project tags use `vMAJOR.MINOR.PATCH`.

| Component | Meaning |
|---|---|
| `MAJOR` | Chapter number |
| `MINOR` | Subchapter number |
| `PATCH` | Meaningful implementation checkpoint |

Examples:

| Tag | Meaning |
|---|---|
| `v0.8.0` | Chapter 00, subchapter 00.08 result: first initialized runnable project |
| `v1.1.0` | Chapter 01, subchapter 01 result, if that subchapter changes the project |
| `v1.1.1` | Meaningful checkpoint within that same subchapter |
| `v3.3.0` | Chapter 03, subchapter 03.03 result, if that subchapter changes the project |

The minor number follows the subchapter number. It is not a sequential release counter.

## Chapter rules

- Chapter 00 starts from the untagged `rs-runframe` repository and produces `v0.8.0` when 00.08 completes the first initialized runnable project. Later `v0.x.x` tags are created only when a Chapter 00 subchapter actually changes that project.
- Chapter 01 onward uses `v1.x.x`, `v2.x.x`, through `v10.x.x`.
- Theory-only subchapters receive no tag.
- If a subchapter does not change the project, no tag is created for it. A later subchapter keeps its own number, so `03.02` can be skipped and `03.03` can still produce `v3.3.0`.
- Patch tags mark meaningful checkpoints, not every commit.

## Immutability and history

Every published tag is immutable.

`rs-runframe` keeps a continuous `main` history. The learner implements each step on that history and may compare with the next tag afterwards.

The tagged next version is the reference outcome. It is not a shortcut around implementation.

## Mapping

`rs-curriculum` points to exact starting and resulting tags.

Each chapter `project-mapping.md` records, for every subchapter:

- Whether the project changes
- The starting tag and resulting tag, when it changes
- That the subchapter is skipped for project work, when it does not

`project-implementation.md` repeats the starting tag and expected resulting tag for that assignment.

## Traceability example

A chapter can teach more concepts than the project needs to absorb at that moment.

| Subchapter | Project change | Resulting tag |
|---|---|---|
| 03.01 | Typed domain models | `v3.1.0` |
| 03.02 | None | skipped |
| 03.03 | Structured errors | `v3.3.0` |
| 03.04 | None | skipped |
| 03.05 | Component interfaces | `v3.5.0` |

Skipped subchapters stay in the curriculum. They simply do not create a project tag.
