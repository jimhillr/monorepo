---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "iam / Permission approvals and reviews / Phase 0: domain and declarations"
order: 10
added: 2026-12-12
---

Phase 0 of [iam decision 0001](../docs/decisions/0001-iam-domain.md) ([plan sections 3 and 6.1](../docs/plans/2026-12-permission-approvals-and-reviews.md#3-declarations)). The domain itself (README, rules, decision, plan, `Domain::Iam`) landed with the decision's PR.

1. List every token and account that holds permissions on a system we run (plan section 6.1) and give each a declaration: its `infra` stack, `scopes` on its `docs/secrets.toml` entry, or its `standards/settings.toml` entry. File a FIX for any with none.
2. Add the permission explanation table (vendor group or scope, plain-words line, credential level) and the legacy and deprecated table, seeded with Cloudflare's Workers Scripts and its replacement Workers roles ([Workers authorization](https://developers.cloudflare.com/workers/authorization/workers/)). Both are repo files secret management and pane read.
3. Add an `iam` actor to `standards/actors.toml` (lens `domain`) that audits declarations against this domain's rules.
4. Decide with the review domain whether permission changes get their own review domain and `iam-reviewer` role or stay under `credential-reviewer`; write it as iam decision 0002 if it changes.

Done when every live token and account has a declaration.
