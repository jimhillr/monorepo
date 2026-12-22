---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 72
added: 2026-12-22
---

Finish moving the odds Container to Durable Object scheduling: delete the old Containers application and the Durable Object class it was bound to. The move gave the Container a new application, `jhr-cp-p1-ewebtgfx` on the new `Oddsmaker` class, because Cloudflare can't change an application's scheduling policy and the replacement can't share the old one's Durable Object namespace. The old application is `[[retired]]` in [standards/resources.toml](../../standards/resources.toml) (`delete_after` 2026-12-29), still bound to the first Oddsmaker's namespace, which migration `v4` in [live/wrangler.toml](../live/wrangler.toml) renamed `RetiredOddsmaker`. Since 2026-12-22 that namespace and both old applications belong to the retired first live Worker (the live Worker moved to `api.bear-down.jimhillr.com` under a new name, with a new application `jhr-cp-p1-pwrme9sc`); on the new Worker `RetiredOddsmaker` has no application, so step 2 no longer waits for step 1 there ([live/src/glue/retired_oddsmaker.rs](../live/src/glue/retired_oddsmaker.rs): starts nothing, clears its storage on a leftover alarm).

1. **Delete the application by IaC, not by hand.** Done: [All Retire Resources](../../.github/workflows/all-retire-resources.yml) (`chores retire-approved`) now deletes `container` entries past `delete_after`. It lists `GET /accounts/{account}/containers/applications`, holds the entry while the name is still claimed on `main` or an instance is active, starting or scheduling, and deletes it with `DELETE .../containers/applications/{id}` (the deploy token has Containers Write, [infra/docs/secrets.toml](../../infra/docs/secrets.toml)). Left: the first run past 2026-12-29 (Mondays 16:00 UTC, so 2027-01-04) deletes it, then the retired live Worker it is bound to; set `deleted` on the entry once the sweep confirms it is gone.
2. **Then delete the class.** A `[[migrations]]` entry with `deleted_classes = ["RetiredOddsmaker"]` and the stub's removal, in a PR after step 1 has run (deleting the class while an application is bound to its namespace may fail the deploy).

Cost: $0 now, at 5x and at 100x (an idle application and an empty namespace cost nothing; the API calls are free).
