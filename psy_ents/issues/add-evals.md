---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

psy_ents has no `evals.toml`, so nothing checks what the book promises. Once [write-first-requirements](write-first-requirements.md) is approved, add `psy_ents/evals.toml` (prefix `PSYE`) with evals that check real content, as [evals.md](../../standards/docs/evals.md#evals) asks:

- A `judge` eval for the story requirements, with a rubric a grader can apply: stanzas of four lines, each line at least five syllables, the science idea named and explained, no writer's notes in the reading text.
- A `ci` check that every deck has the Marp front matter in CONTRIBUTING.md, is listed in the README and the user guide, and has no empty page (a trailing `---`), as a test the docs `ci` task runs; coordinate with [docs-only-ci-checks-nothing](../../issues/docs-only-ci-checks-nothing.md), which owns that task.
- A `cost` eval in `ci` for the $0 promise in `docs/cost.toml`.

A production-stage eval needs somewhere the book is served; that waits on [decide-how-readers-reach-the-book](decide-how-readers-reach-the-book.md). Found by [the small_products audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
