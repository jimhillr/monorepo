---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "iam / Permission approvals and reviews / Phase 2: approval gate"
order: 30
added: 2026-12-12
---

Phase 2 of [iam decision 0001](../docs/decisions/0001-iam-domain.md) ([plan sections 4 and 5](../docs/plans/2026-12-permission-approvals-and-reviews.md#4-the-approval-gate)). Needs [secrets phase 2](../../secrets/issues/mint-in-pane-2-approvals.md) (cards and passkey records).

1. Add a permission check to the `infra` plan guard: a table of resource types that grant a permission, and a plan that touches one waits for a pane approval bound to the plan hash, like a credential apply.
2. A merged change to a declaration becomes a `permission-requested` entry; a scope change on a minted credential is one card with its value change.
3. The permission card (plan section 5): plain line, diff with explanations and scope, holders and users, highest level, end-user risk flags, hashes; Approve, Decline, Ask.
4. Drift cards with Adopt (writes the PR) and Revert.
5. Once two weeks pass with every permission change approved in pane, update repo decision 0010 and `iam/AGENTS.md` to drop the stand-in.
6. Widen the "secret management only issues tokens" rule in `secrets/AGENTS.md` to "secret management issues tokens and records what tokens and accounts may do" (plan choice 3) in the PR that adds the permission cards.

Done when two weeks of permission changes are approved only in pane.
