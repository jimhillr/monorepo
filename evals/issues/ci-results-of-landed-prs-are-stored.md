---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 1: Trust the green"
order: 14
added: 2026-12-26
---

A new `ci` eval has no result until the weekly Nightly CI, and its requirement is amber until then even when it passes in production. Since 2026-12-24 a push to `main` after one gate landing only deploys where the pull request's own `ci` covers it ([mise.md](../../standards/docs/mise.md)), and a pull request's results are never stored. On 2026-12-26, 79 evals said "has no ci results yet", many of them new, and they held back requirements in bear_down, sparkhill and design_system.

Store the `ci` results of the run that covered the landing: the deploy already trusts that run for the same files, so its `evals-results-*` artifacts are the evidence. Load evals run only in PR CI and Nightly CI, so they are in the same gap. Check first whether the [move of CI and deploys to our own runners](../../forge/docs/plans/2026-12-private-github.md) changes where results are kept, and build it there if so. Done when a new `ci` eval has a stored result within an hour of landing.
