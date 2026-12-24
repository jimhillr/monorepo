---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-14
---

Fold Cookbook's management app into Cookbook itself, as [standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 7 sets out and Blue Eel has done (`sparkhill/blue_eel/src/experts`). Jim, 2026-12-19: no separate Cookbook management app, "just have a single app managed via authz". So the management app gets no Auth0 application of its own: curators sign in on Cookbook with its existing client (`CLIENT_ID` in `web/src/auth.rs`), asking for the `cookbook-manage` API audience, and the Worker's authorization decides what they may do.

Step 1 is done (2026-12-23): the library page, the only page the management app has, is in Cookbook at `/curators` (`web/src/curators.rs`), sharing its code with `manage/` through that crate's library, and the Worker allows calls from Cookbook's origin (`COOKBOOK_ORIGINS`). It is on in debug builds only, where the browser tests sign in to it; the live site answers "Page not found". The live management app is unchanged. Step 2 is done too: PostHog stays off the sign-in callback and `/curators` (`web/public/posthog.js`), and the CSP refuses Cloudflare's analytics beacon. Don't build it with `--wasm-split`: that broke Blue Eel's sign-in (PR [#2000](https://github.com/jimhillr/monorepo/pull/2000)).

What is left, in this order; delete this file with the last one:

1. [Admin as an in-app level](../../auth_sdk/issues/admin-in-app-1-library.md) in `auth_sdk`, then [Cookbook's curators as in-app grants](authz-phase-4-cookbook-grants.md), whose access pages go into Cookbook, not `manage/`.
2. [Turn the curators' pages on](one-app-3-turn-curator-pages-on.md).
3. [Retire the management app](one-app-4-retire-management-app.md).

The other `manage-*` issues in this folder (cooking log, recipe and plan editors) land in Cookbook rather than in `manage/`.
