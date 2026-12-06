---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Bring deploy's project files up to the repo rules: `docs/project.toml` still has `tier = "software-development-platform"` and the "written without repo access" comment, with no `plane` or `kind` (planes.md says every `docs/project.toml` gets `plane`; secrets already has `plane = "dev"`, `kind = "service"`); there is no `docs/cost.toml` (COST-001), although the decision's whole design rests on a $0 hard cap that cost.toml can state (Workers Free requests, Durable Objects, Workflows, forge minutes); its issues are in `docs/issues/` rather than `issues/` (AGENTS.md, issue-management.md), where `chores new-issue` writes; and `CONTRIBUTING.md` says human tasks go in `docs/issues/human/`, which AGENTS.md forbids (root `issues/human/` only). Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 9.
