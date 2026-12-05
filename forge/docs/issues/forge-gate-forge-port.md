---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 5: two forges, then three"
order: 30
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md) ("Forges as adapters, and the third forge"). Pull the per-forge glue in forge/merger (`github_glue.rs`, `hub.rs`, the GitLab calls) behind one port with a source (open changes, approvals with their commit, checks, main), a trigger (verified events), a reporter (status, comment, mark merged or close), git (fetch and compare-and-swap push) and a protection check (only the gate may write main). Move GitHub and GitLab behind it with no behaviour change, so Forgejo is a third implementation and not a third copy. Small files, one per forge and part.

Done when the coordinator's code names no forge outside its adapters and the existing tests pass unchanged.
