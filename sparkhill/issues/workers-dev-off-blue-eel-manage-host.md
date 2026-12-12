---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 60
added: 2026-12-12
---

Move Blue Eel's management app to `https://manage.blue-eel.jimhillr.com` ([sparkhill decision 0003](../docs/decisions/0003-management-app-host.md)) once [infra/issues/nested-manage-hosts.md](../../infra/issues/nested-manage-hosts.md) lands: add the host to its Auth0 callbacks and allowed origins (`served_at` in `infra/src/stacks/mod.rs`, keeping the old one until the cleanup; a credential change, `needs-human`), then `DEPLOY_URL` in `blue_eel_manage_worker/mise.toml`, the threat model, names doc, READMEs and the management app guide. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
