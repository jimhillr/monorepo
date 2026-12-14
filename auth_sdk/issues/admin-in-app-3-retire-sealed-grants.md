---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Admin in the app / Phase 3: retire sealed grants"
order: 30
added: 2026-12-14
---

Once no app has a sealed grant ([phase 2](../../sparkhill/issues/admin-in-app-2-blue-eel.md)), retire the sealed-grant machinery that [decision 0006](../docs/decisions/0006-admin-is-an-in-app-role.md) makes unused: the `AUTHZ_PROJECT` and `AUTHZ_OPEN_KEY` step in `standards/tasks/cloudflare-worker-assets.toml`; `chores authz` rules AUZ-001 to AUZ-005 and AUZ-008 that only apply to grants (keep AUZ-006 and AUZ-007, and add one that fails any `authz/grants/` folder); `chores authz seal` and `open`; the `authz-key` mint kind and [its runbook](../../standards/docs/runbooks/authz-keys.md) (kept in a retired section, since runbooks outlive their tasks); [infra/issues/authz-rotate-keys.md](../../infra/issues/authz-rotate-keys.md); and the `seal` feature of `auth_sdk_authz` with its post-quantum crates and their cryptography inventory entries. Mark decision 0001 items 3 to 6 and 9 and decision 0002 item 2 superseded by 0006.
