---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Management app / Phase 1: who can sign in"
order: 15
added: 2026-12-05
---

Give the management app its own Auth0 single-page application in the `infra` auth0 stack (`auth0_client.cookbook_manage`, like `auth0_client.cookbook` in `infra/src/stacks/auth0.rs`), with callbacks and web origins on `https://jimhillr-cookbook-manage.jim-hill-r.workers.dev/` only, no preview wildcard (the Worker has `preview_urls = false`), and localhost in a separate development application as [auth0-callbacks-trust-previews-and-localhost](auth0-callbacks-trust-previews-and-localhost.md) asks. Its access tokens are for the existing `cookbook-manage` API (`https://jimhillr-cookbook-manage.pages.dev/api`, decision 0018 naming). Then put its public client ID in `CLIENT_ID` in `cookbook/manage/src/main.rs`, which today is empty, so the app says "Sign-in isn't set up yet". A credential change (decision 0010, label `credential-change`); it applies with the rest of the stack after [assign-cookbook-manager-role](../../issues/human/assign-cookbook-manager-role.md). See the [roadmap](../docs/roadmap.md).

`ManagementApi::served_at` and the production-only client landed with Blue Eel's management app (2026-12-12), so this is now one line in `management_apis()` in `infra/src/stacks/mod.rs`: `.served_at("https://jimhillr-cookbook-manage.jim-hill-r.workers.dev")` on cookbook's entry, then `mise run synth`. The older patch, superseded: a tested `infra` commit (`ManagementApi::served_at`, one production-only SPA client, `out/auth0` regenerated, runbook step added) is saved as `/mnt/project-files/cookbook-manage/auth0-spa-client.patch` in the project files; copy its runbook step, not its code. Jim asked for this as IaC (2026-12-05).
