---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 3b: the admin's sealed grant"
order: 35
added: 2026-12-12
---

Seal Jim as Blue Eel's admin: `sparkhill/authz/grants/admin/owner-1.sealed`, the one sealed grant in [sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md) item 3, following the [authz keys runbook](../../standards/docs/runbooks/authz-keys.md). Infra Mint makes `SPARKHILL_AUTHZ_OPEN_KEY` (declared as `sparkhill-authz-key` in `infra/docs/secrets.toml`) once Jim approves its run, and the run's summary shows the public recipient. Commit it at `sparkhill/authz/recipient.pub`, pipe Jim's Auth0 `sub` (from his sign-in on the management app's "no access" page) into `chores authz seal --project sparkhill --relation admin --handle owner-1` (never into a log, an issue or the PR), and open one PR with both. The management Worker's deploy then writes `AUTHZ_RELATIONSHIPS` (`AUTHZ_PROJECT` in its `mise.toml`). Grants need Jim's review (`standards/reviewers.toml`, AUZ-005). Until it lands, the Worker grants nobody anything (fails closed).
