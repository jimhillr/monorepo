---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Management app / Phase 1: who can sign in"
order: 15
added: 2026-12-05
---

Put the management app's public Auth0 client ID in `CLIENT_ID` in `cookbook/manage/src/main.rs`, which today is empty, so the app says "Sign-in isn't set up yet". The `infra` auth0 stack now makes that client (`auth0_client.cookbook_manage`, from `.served_at(...)` on cookbook's entry in `management_apis()` in `infra/src/stacks/mod.rs`): a single-page application named `cookbook-manage`, signing in only from `https://jimhillr-cookbook-manage.jim-hill-r.workers.dev`, no preview or localhost origin (the Worker has `preview_urls = false`; a development application is [auth0-callbacks-trust-previews-and-localhost](auth0-callbacks-trust-previews-and-localhost.md)'s job). Its tokens are for the existing `cookbook-manage` API (`https://jimhillr-cookbook-manage.pages.dev/api`).

Auth0 picks the client ID when the client is created, so this waits for Jim to approve the **Infra Apply** run on `main` after the infra change lands (a credential change, decision 0010; step 4 of the [runbook](../../standards/docs/runbooks/assign-cookbook-manager-role.md)). The apply's log names it (`auth0_client.cookbook_manage: Creation complete ... [id=...]`). It is public, not a secret. Then the app needs a curator who holds the role, [assign-cookbook-manager-role](../../issues/human/assign-cookbook-manager-role.md) steps 5 and 6. See the [roadmap](../docs/roadmap.md).
