---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 60
added: 2026-12-12
---

Move Blue Eel's management app's holders to `https://manage.blue-eel.jimhillr.com` ([sparkhill decision 0003](../docs/decisions/0003-management-app-host.md)). The host and its Auth0 callbacks and allowed origins (canonical first, workers.dev kept) landed on 2026-12-13; once the infra apply runs and `https://manage.blue-eel.jimhillr.com/version.json` answers and sign-in works there, change `DEPLOY_URL` in `blue_eel_manage_worker/mise.toml`, the `manage` surface url in the threat model, the names doc, READMEs and the management app guide. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
