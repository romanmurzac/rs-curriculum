# Project integration

This document defines the relationship between `rs-curriculum` and [`rs-runframe`](https://github.com/romanmurzac/rs-runframe).

How a subchapter is taught is defined in [learning-methodology.md](learning-methodology.md). File templates are defined in [curriculum-structure.md](curriculum-structure.md). Tag rules are defined in [versioning-policy.md](versioning-policy.md).

## Two repositories

The repositories stay independent.

| Repository | URL | Owns |
|---|---|---|
| `rs-curriculum` | [https://github.com/romanmurzac/rs-curriculum](https://github.com/romanmurzac/rs-curriculum) | Curriculum, theory, examples, project explanations, and implementation instructions |
| `rs-runframe` | [https://github.com/romanmurzac/rs-runframe](https://github.com/romanmurzac/rs-runframe) | Source code, tests, architecture, and implementation documentation |

`rs-curriculum` teaches Rust and tells the learner what to build. `rs-runframe` is the project the learner builds.

The project repository stays a clean engineering codebase. It contains no tutorial comments and no curriculum explanations. Architecture documents and ADRs are allowed there.

## When the project is involved

Not every subchapter changes `rs-runframe`.

A subchapter uses project files only when they apply:

- `project-explanation.md` explains existing project code.
- `project-implementation.md` tells the learner what to change.
- `project-mapping.md` in the chapter records whether each subchapter changes the project.

If a subchapter has no project impact, those files are omitted and the skip is recorded in `project-mapping.md`.

## What an implementation task references

Every `project-implementation.md` identifies:

- The project repository: `https://github.com/romanmurzac/rs-runframe`
- The required starting tag
- The expected resulting tag
- The relevant project components
- The acceptance criteria

The learner starts from the stated tag, implements the required behavior, and validates the result against the acceptance criteria.

## How the learner uses tags

Project tags are reference points for learning progress.

1. Check out the starting tag named in the implementation instructions.
2. Implement the required change independently.
3. Validate the result.
4. Compare with the resulting tag only after that work is done.

The resulting tag is a reference outcome. It is not a shortcut around implementation, and it is not the only acceptable internal design unless an interface is already part of the public contract.

## Mapping

Curriculum progression and project tags are managed separately and mapped explicitly.

- `CURRICULUM.md` defines what is taught.
- Chapter `project-mapping.md` records which subchapters change `rs-runframe` and which tags apply.
- `project-explanation.md` links to the tagged source it explains.
- `project-implementation.md` names the starting tag and the expected resulting tag.

A missing resulting tag means the subchapter does not change the project.

## Starting point

Chapter 00 begins from the untagged `rs-runframe` repository. Its setup work produces `v0.8.0`, a clean initialized runnable project.

Later chapters continue from the latest project state produced by earlier implementation work. Chapter 01 starts from `v0.8.0`. The exact tags are recorded when each chapter is authored.
