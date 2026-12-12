---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "iam / Permission approvals and reviews / Phase 1: drift and legacy check"
order: 20
added: 2026-12-12
---

Phase 1 of [iam decision 0001](../docs/decisions/0001-iam-domain.md) ([plan sections 6.4 and 7](../docs/plans/2026-12-permission-approvals-and-reviews.md#64-drift)). Needs phase 0's declarations.

1. In the secrets broker's daily Worker cron (no new cron; it's listed by `chores schedules`), read each subject's live permissions and last use from its vendor (Cloudflare token policies and `last_used_on`, GitHub App permissions and installations, Auth0 client grants, Access policies) with read-only credentials, and compare with the declarations.
2. Refresh the legacy table from the vendor's permission-group API where there is one.
3. Until the change log exists ([secrets phase 1](../../secrets/issues/mint-in-pane-1-change-log.md)), write each drift, legacy or unused finding as an issue file in the owning project; after, log `drift-detected` and mark the row.
4. Add the permissions view to the secrets inventory (plan section 8).

Done when a week of daily checks has run and every finding is filed.
