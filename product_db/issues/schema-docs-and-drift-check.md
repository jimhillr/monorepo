---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-14
---

Document each database's expected table design and check it against what the live database really has (Jim, 2026-12-14: "We need a way to document the expected design of tables against what they really have.").

1. A `chores` command reads each database's numbered SQL migrations (today [bear_down/live](../../bear_down/live/migrations), [sparkhill/blue_eel_manage_worker](../../sparkhill/blue_eel_manage_worker/migrations), [forge/gate](../../forge/gate/migrations), [tofu_state](../../tofu_state/migrations) and the auth_sdk flags tables) and generates a Mermaid ER diagram and a table reference (columns, types, keys, indexes) into the owning project's docs. The audit fails when the committed docs drift from the migrations.
2. A post-deploy eval reads the live D1 schema (`sqlite_schema` through the Cloudflare D1 API, read-only) and fails when it differs from the schema the migrations build, so a hand edit or a missed migration shows up. Only the schema is read, never row data. It needs a read-only D1 token declared and approved under [iam](../../iam/AGENTS.md), which the [usage report](usage-report.md) needs too.

One database per product is [decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md).
