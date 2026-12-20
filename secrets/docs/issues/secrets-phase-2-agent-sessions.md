---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Phase 2"
order: 20
---

# Phase 2: agent sessions get short-lived tokens

- Plan: [2026-11-secrets-vision.md section 4.8](../plans/2026-11-secrets-vision.md#48-agent-sessions-credentials)

Replace the long-lived GitLab tokens in the Claude cloud environment with one `JIMHILLR_AGENT_KEY`. Build `chores creds` as git's credential helper and the API token source: it swaps the key at secret management for a 1-hour token with the narrow agent `write` scope (or a 1-day GitLab project token, revoked at job end, until the gate is live). Secret management enforces the write budgets before minting and pages on unusual use. First check the connector registry for a GitLab connector, which would need no variable at all. Asked by Jim, 2026-11-28, after `GITLAB_MONOREPO_TOKEN` leaked into a session log.
