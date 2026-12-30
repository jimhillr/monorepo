---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-20
---

Keep optimizing CI until an ordinary run takes 1 to 2 minutes with almost no fixed overhead (Jim, 2026-12-20: "if we hyper optimize our CI such that it has nearly no overhead and runs in 1-2 minutes, it might be a moot point", and "let's backlog [an] item to continue to optimize CI. It will likely become our cost bottleneck once we make GitHub private"). Private GitHub has 2,000 minutes a month ([plan](../docs/plans/2026-12-private-github.md)), so billed minutes for each run, not only wall time, are the number to cut. Start by measuring with `chores forge minutes`: the fixed jobs every pipeline pays whatever changed (about 4.5 minutes a pipeline by a 2026-12-20 estimate, to confirm), then the per-project jobs. Cut the fixed part first: fewer jobs with a one-minute billing floor each, no setup a prebuilt image or binary can carry ([prebuilt CLIs](ci-minutes-prebuilt-clis.md), [no idle steps](private-github-no-idle-steps.md), [cheaper CI](private-github-phase-2-cheaper-ci.md)), and nothing run for a change that can't affect it. Lower the numbers in [ci-budgets.toml](../ci-budgets.toml) with each cut. A fast run also shortens the landing wait in [decision 0017](../docs/decisions/0017-the-gate-starts-the-run-it-trusts.md), and may make its batching unnecessary. A change of documents only runs nothing since [decision 0024](../docs/decisions/0024-no-ci-for-docs-only-changes.md). Done when the median one-project run finishes in 2 minutes of wall time.
