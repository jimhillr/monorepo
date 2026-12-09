---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Auth0 exit path
order: 40
added: 2026-12-09
---

Pick the self-hosted seat for sign-in (row 7 of the [vendor register](../../reliability/docs/vendors.md#7-sign-in)): an OIDC server we run on nodes we own, because it holds user accounts. Jim, 2026-12-09: "Rauthy might be good, but let's just backlog the self-hosted tech selection for later." Candidates to start from: [Rauthy](https://github.com/sebadob/rauthy) (Rust, Apache-2.0) and [Kanidm](https://github.com/kanidm/kanidm) (Rust, MPL-2.0); Zitadel self-hosted (Go, AGPL-3.0) as the same software as the SaaS seat in [decision 0004](../docs/decisions/0004-backup-sign-in-vendor.md). Compare on: OIDC provider conformance (PKCE, discovery, JWKS, native apps), bcrypt import and keeping Auth0's `user_id` as `sub`, passkeys and MFA, post-quantum TLS ([risk decision 0002](../../risk/docs/decisions/0002-post-quantum-cryptography.md)), storage (SQLite or Postgres) and backups, OpenTofu or config-as-code, upkeep (releases, security record, bus factor), the license against [standards/licenses.toml](../../standards/licenses.toml), and the cost of a node now, at 5x and at 100x. Deliver a proposed auth_sdk decision; don't pick before then. Self-hosted seats wait for nodes we own (no user data on shared FluxCloud nodes).
