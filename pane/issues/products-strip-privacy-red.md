---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 30
added: 2026-12-24
---

Make a product's row in pane's Products strip the privacy light ([risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 6; Jim, 2026-12-24: "Pane should also include a dashboard light for if any privacy issues are currently present"). Builds on [products-strip](products-strip.md) and [admin-attention-counts](../../auth_sdk/issues/admin-attention-counts.md): add `urgent` and `test_passed` to the `privacy` part of `attention()`, still counts and dates only. The row is yellow when something needs a person and none is within 7 days of its date, or the product's workflow test last passed 60 to 90 days ago. It is red when something urgent is open, a request is within 7 days of its date or past it, the test hasn't passed in 90 days, or the product didn't answer. `test_passed` reads "never" until [the test](../../operate/issues/jobs-privacy-workflow.md) lands, which shows yellow, not red, for its first 90 days. Also add a `review` row to [`standards/repo-health.toml`](../../standards/repo-health.toml) for [requests-law.md](../../design_system/docs/privacy/requests-law.md), yellow at 150 days and red at 180, like the Google search audit.
