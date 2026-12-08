---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

List every standing human login that can change a live system ([risk decision 0003](../docs/decisions/0003-just-in-time-zero-trust-access.md) rule 2): Cloudflare, Auth0, GitHub, GitLab, Porkbun, PostHog, Stripe and any other vendor in [settings.toml](../../standards/settings.toml). For each, record who holds it, whether it uses a passkey, which settings still need it because no OpenTofu provider covers them, and whether it can become break-glass only. Write the result as `risk/docs/access-inventory.md`, add an issue per account whose dashboard use can move into `infra` or behind Cloudflare Access, and a human task with its runbook for any passkey Jim has to add.
