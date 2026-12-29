---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 10
added: 2026-11-28
---

Add what each book must be to [docs/requirements.md](../docs/requirements.md), which covers only the website so far (PSYE-001 to PSYE-006). Part of the [evals roadmap](../../evals/docs/roadmap.md).

Base them on what Jim has already chosen in [decision 0001](../docs/decisions/0001-picture-book-series.md), not on the two early Marp decks. Candidates to put to him:

- PSYE-101 (must): every book is 12 spreads and two covers, with one real science word a spread, marked in the verse and never repeated in the series.
- PSYE-102 (must): what is pretend is shown as pretend: purple is kept for powers, and the last spread says what is real.
- PSYE-103 (must): nothing dangerous or scary (item 2), and grown-ups are only there to guide.
- PSYE-104 (should): the verse is rhyming iambic lines, in stanzas of four.
- PSYE-105 (should): every book is built as a print, a review and a booklet PDF with the right pages in the right order.

Open the PR on its own, labeled `needs-human`: Jim approves requirements. The evals are [add-evals](add-evals.md).

These are about the books, not the website, so its live tests can't prove them. A promise about the repo turns green through a [`rule` eval](../../standards/docs/evals.md#rule-evals), which checks `main` every day; one about a command waits for [release binaries checked daily](../../evals/issues/trycmd-cd-and-script-kind.md).
