---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Docs in their domains / Phase 4: Generated indexes"
order: 30
added: 2026-11-28
---

Add `chores docs index`: walk every `*/docs/decisions/`, `docs/plans/` and `docs/runbooks/`, read each record's title and status, and print one table (Markdown or `--json` for pane). Replace the hand-kept tables in `standards/docs/decisions/README.md` and the Quick Links plan list in `standards/docs/README.md` with a pointer to the command. Don't commit the output (decision 0022: tables of every project are generated, not committed). Code, so it waits for the GitLab code gate.

Done when no MR that adds a decision, plan or runbook edits a file outside its own project.

Plan: [standards/docs/plans/2026-11-docs-in-their-domains.md](../standards/docs/plans/2026-11-docs-in-their-domains.md).
