---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2027-01-02
---

Open `/admin` signed in when the admin already is, as Cahokia and Cookbook do ([auth_sdk decision 0011](../../auth_sdk/docs/decisions/0011-open-signed-in.md)): in [session.rs](../admin/src/session.rs), when `silent::remembered()` says so, call `silent::resume` with the admin API's audience, and add `frame-src https://account.jimhillr.com` to the `/admin` policy in [_headers](../web/public/_headers). Ask Auth0 nothing before a press otherwise; today the page asks for its discovery document on every visit. Check first that Auth0 allows the site as a web origin for this application (`product_app` in `infra/src/stacks/auth0.rs` sets it).
