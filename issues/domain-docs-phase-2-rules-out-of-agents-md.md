---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Docs in their domains / Phase 2: Rules out of AGENTS.md"
order: 10
added: 2026-11-28
---

Move each domain's rule bullets from the root `AGENTS.md` into `<project>/AGENTS.md` (plus a `<project>/CLAUDE.md` holding `@AGENTS.md`): cost (vendors, free tiers, GAAP books, actual money), forge (PR drafts, descriptions, labels, review, merge, lifecycle, branch cleanup), infra and secrets (dashboard settings, no secrets in git, second approval) and evals. Keep a one-line pointer in the root file only for rules every agent needs. One docs-only MR per project, each started only when no open MR edits the same lines.

Done when the root `AGENTS.md` holds only ground rules, one-line pointers and the agent thread rules.

Plan: [standards/docs/plans/2026-11-docs-in-their-domains.md](../standards/docs/plans/2026-11-docs-in-their-domains.md).
