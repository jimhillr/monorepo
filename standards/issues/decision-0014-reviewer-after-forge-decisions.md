---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Decision 0014 says `jimhillr-reviewer` is a third GitHub account that approves low-impact PRs, run by the `All Auto Review` workflow. Forge decision 0001 point 2 says the gate "replaces auto-review, jimhillr-reviewer and the human-review label workflow", and forge decision 0005 then brings `jimhillr-reviewer` back as a GitHub App and a GitLab service account holding only the `auto-reviewer` role in `standards/reviewers.toml`. 0014 is marked plain Accepted and AGENTS.md still says "third GitHub account". Add a dated note to 0014 (identity form per forge 0005, approvals counted by the gate per forge 0001 point 5), correct forge 0001 point 2 so it no longer says the reviewer is replaced, and update the AGENTS.md "reviewer account" bullet. See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
