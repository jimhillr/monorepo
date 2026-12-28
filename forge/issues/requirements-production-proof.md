---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
---

Prove forge's musts in production ([requirements](../docs/requirements.md)). Only FORG-004 has production evals, run after each deploy of the gate, the reviewer and the LFS store. FORG-001, FORG-002, FORG-003 and FORG-005 have only `ci` evals, so EVL-004 warns about each and they can't be met. A status check wouldn't prove any of them, so none was added.

What would ([evals decision 0001](../../evals/docs/decisions/0001-what-counts-as-production.md)). All of these are scheduled checks of the live systems, on the job engine rather than a forge schedule ([operate/AGENTS.md](../../operate/AGENTS.md)):

- **FORG-001:** read the newest landings on `main` and fail on one with no `Approved-by:` line, or whose approval is older than its head commit. The daily [`landing-record` rule](../../standards/docs/evals.md#rule-evals) already fails on a landing with no approval in its record (FORG-009); left is comparing each approval's time with its head commit's, which only the forge knows.
- **FORG-002:** read the gate's `/v1/parity`, which answers 200 only when both mains match its ledger. It is behind Cloudflare Access, so the check needs a service binding, not a public request.
- **FORG-003:** run `forge conformance --push-only` against GitLab on a schedule ([conformance-runs-on-a-schedule](conformance-runs-on-a-schedule.md)), and compare GitHub's live rulesets on `main` with the ones in `infra`.
- **FORG-005:** download one known object through the `/ci` door and check its SHA-256 ([lfs-worker-live-check](lfs-worker-live-check.md)).

FORG-004's evals run daily on the job runner, so they no longer go stale between deploys. FORG-006 gets its number from [gate-landing-time-metric](gate-landing-time-metric.md). Part of the [evals roadmap](../../evals/docs/roadmap.md).
