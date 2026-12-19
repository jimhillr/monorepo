---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

genai says "Commits always use the agent identity (`jimhillr-agt <agt@jimhillr.com>` via `chores creds`)" ([AGENTS.md](../AGENTS.md); Step 5 of [docs/orchestration.md](../docs/orchestration.md); "Credentials & identity" in its matrix), but `chores creds setup` only installs the credential helper and adds the remotes: nothing in `chores/src/creds.rs` or `creds_session.rs` sets `user.name` or `user.email`, and the Antigravity runbook sets them by hand with `git config` ([gemini-setup.md](../../standards/docs/runbooks/gemini-setup.md)). The rule also differs from the root [AGENTS.md](../../AGENTS.md) ("Agent commits are clearly an agent's"), which allows `Claude <noreply@anthropic.com>` for local commits, while [forge decision 0005](../../forge/docs/decisions/0005-machine-identities.md) point 3 says every agent commit is `jimhillr-agt <agt@jimhillr.com>`. Claude sessions commit as `Claude` today. Make the three agree: either have `chores creds setup` set the 0005 identity (and say so in genai and the root rule), or drop "via `chores creds`" and point genai at the root rule as the one statement of it. Which one wins is Jim's call if decision 0005 changes. Found by [the docs actor's docs-truth audit](../docs/audits/2026-12-05-docs-docs-truth.md).
