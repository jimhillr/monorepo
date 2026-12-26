---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-03
---

Design a full-fledged cross-plane authorization strategy covering the `dev`, `shared`, and `product` planes: how roles and scopes (for example `forge:write`, `obs:dev-read`, `obs:product-read`, and future product/shared-plane capabilities) are defined, issued, verified, revoked, and kept consistent across services as the monorepo grows. Follow-up requested by Jim (2026-12-03) when accepting Decision 3 of [operate/docs/plans/2026-12-agent-observability-zero-trust.md](../../operate/docs/plans/2026-12-agent-observability-zero-trust.md); builds on [standards/docs/planes.md](../../standards/docs/planes.md) and [secrets/docs/decisions/0002-broker-hardening.md](../../secrets/docs/decisions/0002-broker-hardening.md).
