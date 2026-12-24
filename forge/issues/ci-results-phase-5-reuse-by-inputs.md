---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 50
added: 2026-12-20
---

Reuse results by project inputs ([plan](../docs/plans/2026-12-run-ci-once.md) phase 5). Key each check by a hash of its project's folder plus what its `mise.toml` and `# affected-by:` lines name, so a result holds across PRs and rebases with the same inputs. Nightly CI ignores reuse; a nightly failure on reused inputs becomes a FIX to the input hash. Done when a rebase with no change to a project's inputs needs no new run for it.

Measured 2026-12-24 on 24 PR runs of 13 branches from Dec 20 to 23: 225 of their 386 jobs (58%) had already run on an earlier push of the same branch. The heaviest were changes to shared code, which build 24 to 33 projects on every push (one branch did it five times). That is the most this can save, since some inputs did change between pushes, and the sample is small: up to about 60,000 of the 104,460 billed minutes a month that Pull Request CI was projected at on 2026-12-23, against a budget of 90,000 (60,000 once the [temporary raise](ci-budgets-end-credit-cycle-raise.md) ends). A saving of 15% is enough for today's budget and 43% for the lower one. [Reusing a PR's own earlier passes](../../standards/docs/mise.md#reusing-a-pull-requests-own-passes) came first and needs no results API ([its savings](ci-pr-reuse-check-savings.md)); this to-do then covers reuse across changes, once phases 1 and 4 and [decision 0017](../docs/decisions/0017-the-gate-starts-the-run-it-trusts.md)'s gate-started runs exist.
