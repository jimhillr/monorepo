---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Every visit, signed in or not, fetches `https://account.jimhillr.com/.well-known/openid-configuration` as soon as the wasm starts: `App` in `web/src/main.rs` builds the `WebAuthProvider` in a `use_resource`, and `WebAuthProvider::with_query` starts with OIDC discovery (`flow::discover`). That is a second origin (DNS, TLS) in the first second of every page for the few people who ever sign in, and when it fails the account button shows its error state. Run discovery only when someone presses Sign in or when the page holds a session or a callback `code`, and add a Playwright test that a fresh visit to `/recipe/1` makes no request to the Auth0 host. Curators now sign in on Cookbook itself ([one-app-with-authz](one-app-with-authz.md)), so this no longer closes with `remove-public-sign-in.md`. Evidence in the [perf-budget report](../docs/audits/2026-12-19-performance-perf-budget.md).
