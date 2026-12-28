---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 10
added: 2026-11-28
---

Write `psy_ents/docs/requirements.md` for the picture book series, in the format of [standards/docs/evals.md](../../standards/docs/evals.md) with the `PSYE` prefix ([naming.md](../../standards/docs/naming.md#requirement-prefixes)). psy_ents is a `product` (decision 0019) with none, so its eval coverage badge reads "0%, no requirements". Part of the [evals roadmap](../../evals/docs/roadmap.md).

Base them on what Jim has already chosen in [decision 0001](../docs/decisions/0001-picture-book-series.md), not on the two early Marp decks. Candidates to put to him:

- PSYE-001 (must): every book is 12 spreads and two covers, with one real science word a spread, marked in the verse and never repeated in the series.
- PSYE-002 (must): what is pretend is shown as pretend: purple is kept for powers, and the last spread says what is real.
- PSYE-003 (must): nothing dangerous or scary (item 2), and grown-ups are only there to guide.
- PSYE-004 (should): the verse is rhyming iambic lines, in stanzas of four.
- PSYE-005 (should): every book is built as a print, a review and a booklet PDF with the right pages in the right order.

Open the PR on its own, labeled `needs-human`: Jim approves requirements. The evals are [add-evals](add-evals.md).

Writing them doesn't move the figure by itself: nothing here deploys to a `DEPLOY_URL`. A promise about the repo turns green through a [`rule` eval](../../standards/docs/evals.md#rule-evals), which checks `main` every day; one about a command waits for [release binaries checked daily](../../evals/issues/trycmd-cd-and-script-kind.md).
