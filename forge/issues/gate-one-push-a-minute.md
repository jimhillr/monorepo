---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 120
added: 2026-12-20
---

Nothing counts ref moves a minute for the repository across the relay and the gate, against GitHub's recommended 6 pushes a minute, and the gate may land three changes in one run, each its own push to `main` ([`land.rs`](../merger/src/land.rs) `LEASES_PER_RUN`), against the recommended one merge a minute ([GitHub's documented limits](../docs/research/2026-12-github-limits.md)).

Fix, rule 6 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md): the gate changes `main` on GitHub at most once a minute and puts every landing that is ready into that one push (the landing commits are a chain, so one ref update carries them all, and the branch refs of [decision 0018](../docs/decisions/0018-gate-landed-changes-show-merged.md) go in the same push). The relay refuses a GitHub push past 3 a minute across all callers and says when to try again. Both counts go in the [limits ledger](github-limits-ledger.md). That the merge-rate recommendation applies to our pushes of `main` is inferred, so measure mergeability lag before and after.

Cost now, at 5x and at 100x: none.
