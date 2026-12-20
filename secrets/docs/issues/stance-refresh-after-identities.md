---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`secrets/docs/stance.md` is as of 2026-11-28 and no longer true: it says every value lives in GitHub, which is suspended, so nothing can be read; its holder table misses secret management's Worker secrets, the merger's `MERGE_TOKEN`, GitLab CI variables such as `GATE_READ_TOKEN` and `JIMHILLR_AGENT_KEY`; it says `REVIEWER_TOKEN` retires with the gate, while forge decision 0005 makes the reviewer a GitHub App; and it has no rule for decision 0005 point 6 (App keys only in secret management). The user guide tells readers to look up `secrets.toml`, which doesn't exist yet. Refresh both, saying which parts wait for phase 0. Report: [secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../audits/2026-11-29-secrets-decision-drift.md#7-the-stance-page-is-a-day-stale).
