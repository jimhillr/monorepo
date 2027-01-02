---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2027-01-02
---

Open Cued signed in when the person already is, as Cahokia and Cookbook do ([auth_sdk decision 0011](../../auth_sdk/docs/decisions/0011-open-signed-in.md)). In [session.rs](../web/src/session.rs), ask Auth0 nothing until a press of Sign in, unless `silent::remembered()` says somebody signed in here before; then call `silent::resume` with Cued's audience. Add `frame-src https://account.jimhillr.com` to both copies of the policy and the stored note to Cued's privacy page. Waits for Cued's application at Auth0 ([mvp-go-live](mvp-go-live.md)).
