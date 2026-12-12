---
kind: todo
priority: priority
tags: [agent-generated]
epic: "One access pattern / Phase 2b: Verified email on requests"
order: 25
added: 2026-12-12
---

The "no access" page records a request with the person's email so the admin can tell who is asking, and the admin approves by that email ([access_ui README](../access_ui/README.md#in-the-worker), `server::signed_in`). It must come from a token the Worker verified, never a request body, or anyone could ask for access under someone else's email. Today [`auth_sdk_token_check`](../token_check/README.md) returns only the `sub`, and Auth0 access tokens carry no email. Add an Auth0 post-login Action through the `infra` auth0 stack (IaC, decision 0007) that puts the email in the access token as a namespaced claim only when `email_verified` is true, and have `token_check`'s `User` return it as `email: Option<String>`; a Worker without one records no request and the page says to ask the admin directly. Land it after the Blue Eel management app PR (it also edits `token_check`). Blue Eel's Experts page (sparkhill phase 3c) and [Cookbook's move](../../cookbook/issues/authz-phase-4-cookbook-grants.md) need it. Design: [decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md) item 5.
