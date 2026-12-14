---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 5: sign-in at the edge"
order: 50
added: 2026-12-14
---

Give prerendered sites a sign-in handled by their edge Worker, as [decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md) item 3 says, in [`auth_sdk/edge_flags`](../edge_flags/README.md): `/signin` and `/auth/callback` run the authorization code flow with PKCE against the shared jimhillr account (Auth0, a new web application per site in infra's auth0 stack, a credential change for Jim), checking `state`, and set a short-lived `HttpOnly`, `Secure`, `SameSite=Lax` session cookie on the site's own host; `/signout` clears it. On a flagged page the Worker asks the product API's `GET /v1/flags` for that person over the service binding, sends `Cache-Control: private, no-store` and no `ETag`, and shows the persona banner when one is on. The generated `run_worker_first` ([edge flags phase 1b](../../standards/issues/edge-flags-1b-generated-routes.md)) adds the sign-in paths only while the site declares a flag. No JavaScript (WEB-201). Tests for the flow, a forged or missing `state`, an expired cookie and the fail-closed default; threat model entries for cookie theft and login CSRF. Needs phase 1.
