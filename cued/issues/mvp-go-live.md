---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 5: Safe to open"
order: 140
added: 2026-12-31
---

Finish putting Cued live at `cued.jimhillr.com`. Its sign-in, its address and the owner's help inbox are code. In order, once Infra Apply has made the address and the account service has deployed with Cued in its `PRODUCTS`:

1. **Let the deploy check it**: `DEPLOY_URL = "https://cued.jimhillr.com"` in place of `DEPLOY_PRIVATE` in [worker/mise.toml](../worker/mise.toml), so every deploy is tested at the address.
2. **Check it live**: read the sources' own limit pages again ([decision 0001](../docs/decisions/0001-title-data-from-tvmaze-and-wikidata.md#limits)); headers, CSP and TLS; production evals for every `must` requirement (correct the paths in [evals.toml](../evals.toml); CUED-001 to CUED-008, CUED-010, CUED-011, CUED-013 and CUED-014 are behind sign-in, where no test account signs in live, so each gets a `human-check`); redo [threat.toml](../docs/threat.toml), [isolation.md](../docs/isolation.md) and [cost.toml](../docs/cost.toml) with what is live.
3. **Preview**: move `phase` in [project.toml](../docs/project.toml) in a `needs-human` PR that lists gates PH-301 to PH-307 with their evidence ([product lifecycle](../../standards/docs/product-lifecycle.md#building-to-preview-the-first-real-users)); Jim approves that move. After it, watch the rows written a day: four people who each reach their own daily limit use up Cued's (threat CUED-T9).

Delete the [starter watchlist files](../watchlist/) once Jim has added them to his own list in the app.
