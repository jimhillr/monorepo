---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Mint and approve in pane / Phase 6: permission reviews"
order: 70
added: 2026-12-12
---

Phase 6 of [secrets decision 0004](../docs/decisions/0004-mint-and-approve-in-pane.md) (point 7, [plan section 9.2](../docs/plans/2026-12-mint-and-approvals-in-pane.md#92-permission-reviews-amendment-jim-2026-12-12)). Jim, 2026-12-12: "for each token or account we have regular reviews of the permissions and get approval from a human that the permissions are safe." Needs [phase 1](mint-in-pane-1-change-log.md) (log and inventory) and [phase 2](mint-in-pane-2-approvals.md) (cards and passkeys).

1. Add `secrets/docs/review-cadence.toml` with the cadence and grace per level from plan section 9.2 (`root` and `minting` 30 days, `credential` 60, `write` 90, `read` 180), checked by a `chores` validator in the audit.
2. Declare every account that holds permissions (forge Apps and service accounts, App installations, Cloudflare members and Access policies, Auth0 machine-to-machine apps, Stripe restricted keys, Jim's vendor roles) in its `infra` stack or, until a provider covers it, through its `standards/settings.toml` entry, whose `expect` is the declared side of the card.
3. In the broker's daily Worker cron (the same one as the log export, listed by `chores schedules`), read each subject's live scopes and last use from the vendor, compare with the declaration, and log `drift-detected`, `review-due` and `review-missed`. A review falls due on its cadence, or at once on drift, a legacy or deprecated permission group, an unapproved write or disuse for twice the cadence.
4. A per-vendor table of legacy and deprecated permission groups with their replacements, refreshed from the vendor's permission-group API where there is one. Seed it with Cloudflare's Workers Scripts and its replacement Workers roles ([Workers authorization](https://developers.cloudflare.com/workers/authorization/workers/)).
5. pane review cards: declared versus live scopes, legacy groups, last used, plain-words reach, history; buttons Still safe, Reduce (writes an issue file), Revoke now, Ask. Batch same-level reviews weekly; never batch `root`. Log `reviewed` with outcome, approver and passkey id.
6. Drift: Adopt writes the PR that changes the declaration; Revert lets the next mint restore it.
7. Missed reviews: page Jim after the grace period, set `review-overdue`, refuse to widen the credential; at a second miss revoke only if the vendor reports it unused since the last review.
8. Inventory columns last reviewed, reviewed by, next review due, and statuses `drift`, `review-due`, `review-overdue`, `legacy-scope`.
9. The weekly human issues digest lists due and overdue reviews and points a `settings.toml` check at its card once the subject has one.

Done when every inventory row and declared account has had one review in pane, and a drill with a review left past its grace pages Jim and refuses a widening request.
