# Contributing

This repository is a self-paced curriculum for individual learners. Contributions are welcome when they improve accuracy, clarity, completeness, or consistency.

The curriculum is designed for learning the language through concepts and project work. Changes should preserve that method.

## Before changing content

Read these documents first:

- [README.md](README.md) for purpose and audience
- [CURRICULUM.md](CURRICULUM.md) for chapter and subchapter structure
- [docs/learning-methodology.md](docs/learning-methodology.md) for how each concept is taught
- [docs/curriculum-structure.md](docs/curriculum-structure.md) for directory and file templates
- [docs/project-integration.md](docs/project-integration.md) for the relationship with `rs-runframe`
- [docs/versioning-policy.md](docs/versioning-policy.md) for project tags
- [docs/references-policy.md](docs/references-policy.md) for source selection and citation

`CURRICULUM.md` is the single source of truth for chapter and subchapter structure. Chapter READMEs navigate. They do not restate the curriculum.

## What belongs here

- Theory, examples, references, project explanations, and implementation instructions
- Corrections to Rust facts, compiler behavior, or official documentation links
- Curriculum gaps that belong in an existing chapter
- Template or documentation fixes that keep the repository consistent

## What does not belong here

- Standalone exercises or disconnected coding challenges
- Project solution code in `project-implementation.md`
- Function signatures or a prescribed internal design, unless an interface is already part of the public contract
- Tutorial comments or curriculum explanations inside `rs-runframe`
- Nightly-only material presented as stable Rust
- Duplicated chapter descriptions across `README.md`, `CURRICULUM.md`, and chapter READMEs

Project source changes belong in [`rs-runframe`](https://github.com/romanmurzac/rs-runframe), not in this repository.

## Authoring rules

- Follow the chapter and subchapter templates exactly.
- Create `project-implementation.md` when the subchapter changes the project.
- Create `project-explanation.md` once a previous project version exists and the current subchapter changes the project.
- Do not create an empty `project-explanation.md` before a previous project version exists.
- Record a skip in `project-mapping.md` only when the subchapter cannot introduce anything new to the project.
- Keep examples small, focused, and independent of the project solution.
- Name example files `01-minimal`, `02-progressive`, and `03-engineering` so they sort in study order.
- Cite sources according to the references policy, preferably with specific sections.
- Keep learning outcomes at chapter level only, in `CURRICULUM.md`.
- Record project changes and tags in the chapter `project-mapping.md`.

## Changing the curriculum structure

A change to chapter titles, subchapter IDs, scope, or learning outcomes must update `CURRICULUM.md` first.

If a structural change affects directories, templates, or project mapping, update those files in the same change.

Do not add a twelfth chapter unless the existing eleven cannot hold the topic without breaking the learning sequence.

## Changing project tags

Published `rs-runframe` tags are immutable.

If curriculum instructions point to a tag, that tag must exist and match the documented starting or resulting state.

A project-changing subchapter creates at least one project tag. It can create several tags when the lesson needs more than one checkpoint.

## Review checklist

Before accepting a content change, confirm that:

- The change matches `CURRICULUM.md`
- The template and section order are intact
- Theory, examples, explanations, and implementation remain separate
- No project solution code was added
- References are specific and current
- Project tags, when present, follow the versioning policy

## License

By contributing, you agree that your contribution is released under the [MIT License](LICENSE).
