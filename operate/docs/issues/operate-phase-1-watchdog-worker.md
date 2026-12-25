---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Operate 0002 / Phase 1: watchdog Worker"
order: 10
added: 2026-11-28
---

Build the watchdog in the `operate` project ([operate decision 0002](../decisions/0002-observability.md)): a Rust Worker on one Cron Trigger (every 5 minutes) that reads `operate/checks.toml` and checks every production URL and Worker (status and, where an eval defines one, a content marker) with the `jimhillr-evals` user agent, and writes results to Analytics Engine. Add an audit check that every project's production `DEPLOY_URL` and every Worker in `standards/resources.toml` has a check. The event hub ([operate/events](../../events/README.md)) has no public address, so its check reads `reports/event-hub.json` in operate's R2 bucket: page on each entry in `alerts` by its `key`, and on a report over 26 hours old once the hub has a sender. Alerts only log in this phase. Also find out whether Cloudflare Monitors (SQL alerts) are on the Free plan and record the answer in the decision's Revisit section. Turn `observability` from a docs project into a Rust Worker project, and update its cost.toml, threat.toml and user guide and the radar exemplar. The three alarm levels are designed first, in [operate-three-alarm-levels](operate-three-alarm-levels.md); a product that lists its own `problems` at `/infoz` (Bear Down live, `bear_down/live/src/watch.rs`) needs only that list read. A product's own checks stay in the product ([planes](../../../standards/docs/planes.md), rule 5): `operate/checks.toml` holds only what isn't a product's.
