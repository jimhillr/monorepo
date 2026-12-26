---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Review roles / Phase 1: model, file and planes"
order: 10
added: 2026-11-28
---

Finish phase 1 of [decision 0019](../../standards/docs/decisions/0019-review-roles.md). [`standards/reviewers.toml`](../../standards/reviewers.toml) exists, with the planes. Add a `review_roles` module in `chores` (parse, the fixed rules, the check over domain and project cells and scopes), and make `chores gate` read it for the `requirements` and `cost` domains. Add audit rules REV-001 (the file breaks a fixed rule or names an unknown role or scope) and REV-002 (a top-level folder is in no plane or in two, or a project's `docs/project.toml` `plane` disagrees with the file). Document REV-002 in `standards/docs/planes.md` ("Where the labels live") and say which file wins. Found by the [planes actor](../../standards/docs/audits/2026-11-29-planes-decision-drift.md#7-plane-membership-has-two-sources-and-no-audit-check).
