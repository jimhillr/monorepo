---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Merged, not closed
order: 20
added: 2026-12-05
---

Make MRs the gate lands show Merged on GitLab too, once GitLab CI is back on. Moving the MR's branch to the landing commit starts a GitLab branch pipeline, so first add a .gitlab-ci.yml workflow rule that skips pipelines on a gate-committed head, or push the branch separately with the ci.skip push option. Then record the branch for GitLab MRs in coord_glue.rs (today it is left empty). Design: [merged, not closed](../research/2026-12-merged-not-closed.md#gitlab-mrs-same-mechanism-later). Done when an MR the gate lands shows Merged with no extra pipeline.
