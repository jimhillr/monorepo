---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "iam / Permission approvals and reviews / Phase 4: least privilege"
order: 50
added: 2026-12-12
---

Phase 4 of [iam decision 0001](../docs/decisions/0001-iam-domain.md) ([plan section 10](../docs/plans/2026-12-permission-approvals-and-reviews.md#10-phases)). Work the findings the reviews produce: drop permissions vendors report unused, move every legacy group to its replacement (starting with Cloudflare Workers Scripts to Workers roles, which the Worker hosts work files in `infra/issues/`), and scope permissions to named resources where the vendor allows (Workers roles on named Workers, DNS on named zones).

Done when no `legacy-scope` row is older than 30 days.
