---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Give Workers that use D1 one Rust way to run integration tests locally and in CI, per [decision 0038](../../standards/docs/decisions/0038-database-migrations.md): a `chores` command that builds the Worker, applies its migrations and seed fixtures to a fresh local D1, starts `wrangler dev --local`, runs the project's HTTP test cases, and stops it. Then (expand, then contract) run main's Worker build against the branch's migrations, so a migration that breaks the code already deployed fails before deploy. Port [tofu_state/tests/e2e.sh](../../tofu_state/tests/e2e.sh) onto it (QUAL-404: no .sh). Never against Cloudflare (PERF-201).
