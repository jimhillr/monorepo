---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 3b: the admin's sealed grant"
order: 35
added: 2026-12-12
---

Seal Jim as Blue Eel's admin: `sparkhill/authz/grants/admin/owner-1.sealed`, the one sealed grant in [sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md) item 3. It needs two things that aren't there yet: sparkhill's public sealing key `sparkhill/authz/recipient.pub` and `AUTHZ_OPEN_KEY` in its deploy environment, from [infra: mint a key per product](../../infra/issues/authz-phase-3-mint-keys.md) (a credential change, Jim approves), and Jim's Auth0 `sub`, which the management app's "no access" page shows him after his first sign-in once [phase 3](blue-eel-manage-3-app-shell-and-letters.md) deploys (decision 0002 item 10). Then pipe the `sub` into `chores authz seal --project sparkhill --relation admin --handle owner-1` (never into a log or the PR), and have the management Worker's deploy job write `AUTHZ_RELATIONSHIPS` from `chores authz open --project sparkhill`. Grants need Jim's review (`standards/reviewers.toml`, AUZ-005). Until it lands, the Worker grants nobody anything (fails closed).
