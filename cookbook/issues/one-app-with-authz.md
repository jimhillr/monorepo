---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-14
---

Fold Cookbook's management app into Cookbook itself, as [standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 7 sets out and Blue Eel has done (`sparkhill/blue_eel/src/experts`). Jim, 2026-12-19: no separate Cookbook management app, "just have a single app managed via authz". So the management app gets no Auth0 application of its own (the infra change that would have made one, PR [#1726](https://github.com/jimhillr/monorepo/pull/1726), was dropped): curators sign in on Cookbook with its existing client (`CLIENT_ID` in `cookbook/web/src/auth.rs`), asking for the `cookbook-manage` API audience, and the Worker's authorization decides what they may do.

Steps: move each role's pages (library, recipe and plan editors, cooking log) from `cookbook/manage` into `cookbook/web` behind the Worker's authorization, adopt in-app admin ([auth_sdk decision 0006](../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)) as it moves, keep tokens in memory, set one Content Security Policy, check the bundle budget (split the curator pages to a lazy bundle past 20%), then retire `cookbook/manage`, the `jimhillr-cookbook-manage` Worker and its `cookbook-manage.jimhillr.com` and `workers.dev` hosts under the [resources rules](../../standards/docs/resources.md) with Jim's approval (`needs-human`). The other `manage-*` issues in this folder then land in Cookbook rather than in `cookbook/manage`.

Turning the curator pages on waits for a free second factor or passkey-only sign-in for curators ([second-factor-on-auth0-free](../../auth_sdk/issues/second-factor-on-auth0-free.md)), or for Jim to accept password-only curator sign-in in writing ([risk-model-claims-curator-mfa](risk-model-claims-curator-mfa.md)).
