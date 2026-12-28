---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Operate 0005 / Phase 2: the watchdog"
order: 10
added: 2026-11-28
---

Build the watchdog in the `operate` project ([operate decision 0002](../decisions/0002-observability.md), as amended by [decision 0005](../decisions/0005-three-alarm-levels.md)): a Rust Worker on one Cron Trigger (every 5 minutes). It sends nothing in this phase; [pages](operate-pages-to-the-phone.md) come next.

1. **Products and services say what is wrong.** The build reads every [`problems.toml`](operate-problems-file.md), and each look asks its `ask` Worker for `problems` over a service binding, because public answers never say why ([security rule 12](../../../standards/docs/security.md#rules)). A product's own checks stay in the product ([planes](../../../standards/docs/planes.md), rule 5).
2. **What nobody else can say** is in `operate/checks.toml`: whether every production URL and Worker answers (status and, where an eval defines one, a content marker), and each forge's public status and our repository on it (read only, no token). Requests carry the `jimhillr-evals` user agent. An audit check fails when a production `DEPLOY_URL` or a Worker in `standards/resources.toml` has no check.
3. **The event hub** ([operate/events](../../events/README.md)) has no public address, so its check reads `reports/event-hub.json` in operate's R2 bucket: a problem for each entry in `alerts` by its `key`, and one for a report over 26 hours old once the hub has a sender.
4. **It remembers.** Open problems and 90 days of ended ones are in a Durable Object, with the time each opened and ended. Results also go to Analytics Engine for charts.
5. **Pane reads it** over a service binding, in place of asking products itself (`pane/cloudflare/src/watched.rs`), so a light and a page never disagree. The light keeps asking the product directly if the watchdog doesn't answer.

Also find out whether Cloudflare Monitors (SQL alerts) come with our plan, and write the answer in decision 0002's Revisit section. Update `operate`'s cost.toml, threat.toml, user guide and the radar exemplar.
