---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Cahokia and Cookbook sign in through one Auth0 tenant (`dev-jdadpn4pckxevrv5.us.auth0.com`, `infra/src/stacks/mod.rs`), so they share one pool of user accounts and one single sign-on session: signing in to one signs a person in to the other without asking, and each product's users are visible to anyone who administers the other. AGENTS.md treats products as separate companies that own their data and answer their own users (decision 0021), and a product that is promoted or sold couldn't take its users with it. The tenant is also a `dev-` tenant used for production. Write a short decision for the risk and shared-plane owners: one Auth0 Free tenant per product (check that Auth0's Free terms allow several tenants per account at $0; each needs its own infra credentials from Infra Mint), or Auth0 Organizations within one tenant (check its Free-plan limits), with what each costs, how close it gets to the free limits (25,000 MAU per tenant) and the Claude Code effort. Until then, record the shared tenant as an information-disclosure threat in `cahokia/docs/threat.toml`. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-cahokia-risk.md).
