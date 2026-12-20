---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

AR-13 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). `POST /stop` on secret management (`service/src/glue.rs`) takes any `host` string from any caller holding the agent key and refuses mints for that host for an hour, so one looping thread keeps every thread off both forges, and each new `host` (on `/mint` too) creates a Durable Object. Accept only `github.com` and `gitlab.com` before calling the object, log which session or key asked, and let Jim clear a stop from the admin page behind Access. Tests in `policy.rs`. $0.
