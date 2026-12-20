---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

`forge/merger` and `secrets/service` already deploy SQLite Durable Objects, and homer's [decision 0001](../../homer/docs/decisions/0001-web-ui-data-source.md) plans a third for its lookup cap, but `standards/radar/limits.toml` and `standards/docs/free-tiers.md` list no Durable Object limit (requests, duration, SQLite rows read and written, storage on Workers Free), and `standards/radar/detectors.toml` doesn't count `durable_objects` bindings. So COST-005 and COST-007 can't see the shared free limits these three use, and each decision just asserts "included in Workers Free". Add the Workers Free Durable Object limits (from Cloudflare's pricing docs, with `checked`) under the Cloudflare Workers blip, a detector that counts DO classes, and the usage lines in the cost.toml of each project that has one. Found by the homer actor's cost-drift audit: [report](../../homer/docs/audits/2026-12-05-homer-cost-drift.md).
