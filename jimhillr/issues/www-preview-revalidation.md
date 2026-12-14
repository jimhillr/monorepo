---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Edge flags / Fix: preview shows the cached public page"
order: 5
added: 2026-12-14
---

Signing in at `www.jimhillr.com/preview` still shows the home page without the sponsor buttons (Jim, 2026-12-14). The live setup is right (route, Access application, `ACCESS_TEAM` and `ACCESS_AUD`); the likely cause is in [glue.rs](../www_worker/src/glue.rs): the Worker passes the browser's request, with `If-None-Match` and `If-Modified-Since`, to the static assets and copies the asset's `ETag` onto the page it rewrites, so after sign-in the browser revalidates its cached public copy, gets the assets' `304`, and shows it again. Strip the conditional headers before reading an HTML asset, drop `ETag` and `Last-Modified` from rewritten pages, and send `private, no-store` while any flag is in `preview`. Add a test for a conditional request from a previewer. This keeps the sponsor preview working until [phase 6 of flags and personas](flags-personas-6-www-off-preview.md) replaces `/preview` ([auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)).
