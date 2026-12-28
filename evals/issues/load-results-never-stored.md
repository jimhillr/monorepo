---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 12
added: 2026-12-28
---

No `load` result has ever reached the `evals-results` branch: `grep '"kind":"load"'` finds none in any project's files on 2026-12-28. So every requirement with a load eval says "has no ci results yet" and stays amber, whatever its live checks say: six musts (BEAR-008, SPRK-015, 016, 017, 032 and 034), and BEAR-010, BEAR-015, SPRK-008 and OPER-003.

The load runs do happen: `mise run perf` is in `.github/workflows/mise-projects.yml`, before `mise run evals`, with the same `EVALS_RESULTS` file. Not checked, because it needs a look at a real run's artifact: whether the file `evals-results-bear_down-live` of a pull request that changed `bear_down/live` holds `load` lines.

- If it does, they are lost on the way to the branch: `evals landed` (`cli/src/landed.rs`) picks a landed pull request's results, and Nightly CI's Sunday run stores its own.
- If it doesn't, `evals.sh perf` doesn't write where the step after it reads.

Fix it, with a test that a load line survives from the run to the branch. Done when the six musts have a `load` result. Worth about 0.9 points of coverage. Part of the [evals roadmap](../docs/roadmap.md).
