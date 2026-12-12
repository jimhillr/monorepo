---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-02 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). One token, `jimhillr-deploy` (Pages, Workers Scripts and D1 write, whole account), deploys every project, so a product project's deploy can replace the broker, the merger, the reviewer, tofu-state and sponsor and read their secrets (binding names in the deck). Declare and mint one deploy token per plane, scoped to named Workers and Pages projects where Cloudflare allows, and give each project's deploy job only its plane's token. Deploy dev-plane Workers from their own environment with Jim as a required reviewer. This is [phase 4](permissions-4-least-privilege.md) of the plan pulled to the front for this one token; the broker half is [broker-changes-are-minting-changes](../../secrets/docs/issues/broker-changes-are-minting-changes.md). A credential change (decision 0010). $0.
