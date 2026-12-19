---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Forge decision [0001](../docs/decisions/0001-provider-agnostic-processes.md) still reads as if nothing replaced parts of it. Point 2 says the gate "merges on the primary and then pushes main to every mirror" and "replaces auto-review, jimhillr-reviewer and the human-review label workflow"; [0007](../docs/decisions/0007-gate-pushes-to-both-forges.md) removed the primary and the mirror, and [0005](../docs/decisions/0005-machine-identities.md) and [0008](../docs/decisions/0008-reviewer-runner-and-private-github.md) kept `jimhillr-reviewer` as a narrow App. Point 6 ("one machine account per host") is amended by 0005, which says so, but 0001 doesn't. Add an "Amended by" line under each of those points naming the later decision, without rewriting the original text, so a reader of 0001 isn't sent the wrong way. Docs only. See the [audit report](../docs/audits/2026-12-05-operate-decision-drift.md).
