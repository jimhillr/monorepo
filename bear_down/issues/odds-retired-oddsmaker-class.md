---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 72
added: 2026-12-22
---

Finish moving the odds Container to Durable Object scheduling: delete the old Containers application. The move gave the Container a new application, `jhr-cp-p1-ewebtgfx` on the new `Oddsmaker` class, because Cloudflare can't change an application's scheduling policy and the replacement can't share the old one's Durable Object namespace. Both older applications, `jhr-cp-p1-vkhaar0b` (the first) and `jhr-cp-p1-ewebtgfx`, are `[[retired]]` in [standards/resources.toml](../../standards/resources.toml) (`delete_after` 2026-12-29), each bound to a namespace on the retired first live Worker (the live Worker moved to `api.bear-down.jimhillr.com` under a new name on 2026-12-22, with a new application `jhr-cp-p1-pwrme9sc`).

1. **Delete the application by IaC, not by hand.** Done: [All Retire Resources](../../.github/workflows/all-retire-resources.yml) (`chores retire-approved`) now deletes `container` entries past `delete_after`. It lists `GET /accounts/{account}/containers/applications`, holds the entry while the name is still claimed on `main` or an instance is active, starting or scheduling, and deletes it with `DELETE .../containers/applications/{id}` (the deploy token has Containers Write, [infra/docs/secrets.toml](../../infra/docs/secrets.toml)). Left: the first run past 2026-12-29 (Mondays 16:00 UTC, so 2027-01-04) deletes both, then the retired live Worker they are bound to; set `deleted` on the three entries once the sweep confirms they are gone, then delete this file.
2. **Delete the class.** Done (2026-12-22): on the new Worker no application was ever bound to `RetiredOddsmaker`, so migration `v6` in [live/wrangler.toml](../live/wrangler.toml) deletes it and its stub is gone. The old namespace on the retired Worker goes with that Worker.

Cost: $0 now, at 5x and at 100x (an idle application costs nothing; the API calls are free).
