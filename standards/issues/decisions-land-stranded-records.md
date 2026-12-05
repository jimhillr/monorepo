---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Accepted decisions and standards cite repo decisions 0022 (project metadata, PR #922), 0023 (observability, #924), 0024 (internal sign-in, #926), 0026 (shared resource migration guides, #943), 0027 (one jimhillr account, #939), 0030 (backups, #996) and 0032 (performance testing, #1001) as if they exist, but none is in `standards/docs/decisions/`: their GitHub PRs were stranded open when GitHub writes stopped. Links in 0013, 0029, `product-lifecycle.md` (gates G1, G9, G14) and the glossary are dead, and nine product promotion gates rest on records nobody can read. For each one, either land it (re-open it as a GitLab MR, renumbered in its owning project's `docs/decisions/` under the domain-docs rule if it belongs to one domain) or remove the citations, and list which stranded GitHub PRs are superseded so PR triage can close them. See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
