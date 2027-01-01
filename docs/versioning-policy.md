# Versioning policy

This document defines how `rs-runframe` tags relate to the curriculum.

How the learner uses those tags is defined in [project-integration.md](project-integration.md). Chapter mappings are recorded in each chapter's `project-mapping.md`.

## Purpose

Curriculum progression drives learning. Project evolution drives tags.

Every theoretical concept belongs in the curriculum. A subchapter that can add something to `rs-runframe` produces at least one project tag after that change. The change can be small. A subchapter produces several tags when one lesson needs more than one checkpoint.

A skip is an exception. A subchapter skips project work only when it cannot introduce anything new to the project. The mapping records that skip and the reason. Skip is not the default.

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
| `v0.1.0` | Chapter 00, subchapter 00.01 result: named project repository |
| `v0.8.0` | Chapter 00, subchapter 00.08 result: initialized runnable project |
| `v1.1.0` | Chapter 01, subchapter 01.01 result |
| `v1.1.1` | Meaningful checkpoint within that same subchapter |
| `v3.3.0` | Chapter 03, subchapter 03.03 result |

The minor number follows the subchapter number. It is not a sequential release counter.

## Chapter rules

- Chapter 00 starts from the untagged `rs-runframe` repository. Each Chapter 00 subchapter produces `v0.1.0` through `v0.8.0`. 00.08 produces `v0.8.0` when the first initialized runnable project is complete.
- Chapter 01 onward uses `v1.x.x`, `v2.x.x`, through `v10.x.x`.
- A subchapter that changes the project produces at least one tag.
- A subchapter can produce several tags when the lesson needs several checkpoints. The first result is `vMAJOR.MINOR.0`. Later checkpoints in the same subchapter use `vMAJOR.MINOR.1`, `vMAJOR.MINOR.2`, and so on.
- The minor number follows the subchapter number. `03.02` produces `v3.2.0`.
- Patch tags mark meaningful checkpoints, not every commit.
- A skip is recorded only when the subchapter cannot introduce a project change.

## Immutability and history

Every published tag is immutable.

`rs-runframe` keeps a continuous `main` history. The learner implements each step on that history and may compare with the next tag afterwards.

The tagged next version is the reference outcome. It is not a shortcut around implementation.

## Mapping

`rs-curriculum` points to exact starting and resulting tags.

Each chapter `project-mapping.md` records, for every subchapter:

- The project change, or the recorded skip and its reason
- The starting tag and resulting tag or tags

`project-implementation.md` repeats the starting tag and expected resulting tag for that assignment.

## Traceability example

Each subchapter adds a small project increment that uses the concepts taught there.

| Subchapter | Project change | Resulting tag |
|---|---|---|
| 01.01 | Print the application name | `v1.1.0` |
| 01.08 | Move that print into a function | `v1.8.0` |
| 01.11 | Move that function into a module | `v1.11.0` |
| 03.01 | Typed domain models | `v3.1.0` |
| 03.03 | Structured errors | `v3.3.0` |
