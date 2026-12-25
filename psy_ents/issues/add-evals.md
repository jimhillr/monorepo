---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

psy_ents has no `evals.toml`, so nothing checks what the books promise. Once [write-requirements](write-requirements.md) is approved, add `psy_ents/evals.toml` (prefix `PSYE`) with evals that check real content, as [evals.md](../../standards/docs/evals.md#evals) asks:

- `cargo` evals in `ci` on the [CLI](../cli/README.md)'s tests, reading `v3/manuscripts/books.json`: 12 spreads and 10 words a book, no word repeated in the series, each word marked in its verse.
- A `judge` eval for the story requirements, with a rubric a grader can apply: rhyming four-line verses, the science word used rightly, nothing scary, nothing pretend stated as real.
- A `cost` eval in `ci` for the $0 promise in `docs/cost.toml`.

A production-stage eval needs somewhere the books are served; that waits on [decide-how-readers-reach-the-book](decide-how-readers-reach-the-book.md). Found by [the small_products audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
