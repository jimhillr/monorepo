---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 4: workers.dev off"
order: 120
added: 2026-12-12
---

Turn `workers.dev` off for every Worker once its holders have moved to its `jimhillr.com` host (phase 3): set `workers_dev = false` and `preview_urls = false` in each `wrangler.toml` (pane, telemetry, secret management, forge merger and reviewer, tofu_state, sponsor, Blue Eel manage, cookbook manage), move each threat model's `workers.dev` surface to the `jimhillr.com` host in the same PR (the live check in `risk/model/src/live.rs`, `claims_worker`, only counts a surface on the `workers.dev` address today, so teach it to count the Worker's custom domain first, or every Worker becomes an orphan), drop the old hosts from pane's Access app and Blue Eel manage's Auth0 settings (credential changes, `needs-human`), and let the deploy and the next [All Public Surfaces](../../.github/workflows/all-public-surfaces.yml) run show no Worker answering on `jim-hill-r.workers.dev`. Then mark the [preview URLs issue](../../issues/workers-preview-urls-off.md) done and update the remaining docs. Jim chose this over renaming the subdomain on 2026-12-12, so the account's `jim-hill-r` subdomain stays registered (nothing answers on it) and is never released for someone else to claim. [Plan](../docs/plans/2026-12-workers-dev-off.md).
