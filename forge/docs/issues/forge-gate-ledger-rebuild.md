---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 5: two forges, then three"
order: 40
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md) ("Cloudflare is the shared point of failure"). The coordinator's ledger lives only in one Durable Object. Every landing carries `Gate-run:` and the other trailers, so make a fresh Durable Object able to rebuild its ledger from the forges: read each main, find the newest commit they share that the gate made, adopt it, and queue a catch-up for a forge that is behind. Rebuild the queue from open changes and their approvals. Add a reliability drill that loses the coordinator's state.

Done when a sandbox coordinator with empty storage resumes landing with no hand-written recovery.
