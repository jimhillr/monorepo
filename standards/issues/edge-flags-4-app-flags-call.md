---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 4: browser apps read the flags API"
order: 40
added: 2026-12-13
---

Give the `flags` crate ([decision 0018](../docs/decisions/0018-feature-flags.md#amendment-flags-cost-nothing-when-unused-on-one-hosting-pattern-jim-2026-12-13) item 4) a browser reader for Dioxus apps: one `GET /v1/flags` per session to the product's `api.<product>.jimhillr.com` host with the app's site pass or its own sign-in token, cached, falling back to code defaults on any failure. When an app declares no flags the call is compiled out, so it makes zero API requests. Add a test for both, and a note in the crate's README that hidden parts still ship in the app's bundle (item 5), so a feature whose existence must stay private is prerendered or checked on a server. Needs phase 3 first.
