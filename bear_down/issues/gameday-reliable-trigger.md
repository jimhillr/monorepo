---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 3: Fast guide"
order: 45
added: 2026-12-13
---

Start the game-day guide refresh on a clock that keeps time. On 2026-12-13, an NFL Sunday, GitHub created 1 of the 10 runs [bear-down-gameday.yml](../../.github/workflows/bear-down-gameday.yml) asked for, 8 hours late, and this repo's other schedules start 12 to 16 hours late (measured in [fast-guide-refresh](fast-guide-refresh.md) step 3). GitHub documents that scheduled runs can be delayed or dropped under load, so a final can miss the guide until Nightly CD, which itself starts hours late. The rebuild is about 3 minutes once started; the start is the gap.

Proposal, for Jim to sign off because it needs a new permission: a dev-plane Cloudflare Worker cron (free plan, $0 now, at 5x and at 100x for one product; the free plan allows 5 cron triggers per account, the tightest limit) that, every 10 minutes in the game windows, calls GitHub's `workflow_dispatch` for bear-down-gameday.yml with `actions: write` on this one repository, a token minted per call from the broker (never stored), declared and approved in pane ([iam decision 0001](../../iam/docs/decisions/0001-iam-domain.md)). The workflow's `check` job then decides as now. Ruled out: the live scores Worker dispatching on a final (product plane calling a dev-plane service, which [planes](../../standards/docs/planes.md) forbids), GitLab pipeline schedules (about 570 CI minutes a month against a 400-minute budget), and simulating off GitHub (no 4-core runner we pay nothing for). When it lands, drop the workflow's own schedule or keep it as the fallback, and update the user guide's timing.
