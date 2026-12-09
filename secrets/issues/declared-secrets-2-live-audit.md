---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Declared secrets / Phase 2: daily live audit"
order: 20
added: 2026-12-08
---

Phase 2 of [secrets decision 0003](../docs/decisions/0003-declared-secrets-named-by-kind.md). A daily read-only workflow (documented under no hidden crons) that lists the names and types every target holds (Cloudflare Worker and Pages bindings, Secrets Store, GitHub repository and environment secrets and variables, GitLab CI variables) with per-job, short-lived read tokens, and compares them with the declarations. The reader drops every value before anything else sees it, with a test proving no value reaches logs or output. Findings: a secret-kind name stored as plain opens a FIX whose runbook is revoke, rotate, store right (treat it as leaked); a secret whose name does not end in the reserved set opens a FIX (rename it, or move it to a variable if it is not secret); a name present but undeclared is drift. Done when it reports today's state once and files its findings.
