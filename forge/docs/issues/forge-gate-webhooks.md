---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 3: events, not polling"
order: 10
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md) ("Events first") and the [gate latency note](../research/2026-12-gate-latency.md). Make the coordinator act on forge events instead of waiting for its poll: GitHub App webhooks for reviews, check suites, labels, pushes to PR branches and pushes to main, then GitLab's project webhook. Verify each signature as [forge/reviewer](../../reviewer/README.md) does. An event only makes the coordinator read that change from the forge again; nothing in an event's body is trusted, and a test proves a forged event can't land anything. The minute poll stays as the backstop and logs each change it found before an event did. A push to main that isn't the gate's becomes a stop within seconds.

Done when approval to landed is under 2 minutes at the median over a week and the poll finds fewer than one change in twenty first.
