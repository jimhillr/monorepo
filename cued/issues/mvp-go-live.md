---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 5: Safe to open"
order: 140
added: 2026-12-31
---

Put Cued live at `cued.jimhillr.com`. The Worker and its database are already deployed with no public address (`DEPLOY_PRIVATE` in [worker/mise.toml](../worker/mise.toml)). In order:

1. **Sign-in, as code** (its own `infra` PR and two runs Jim approves). Auth0's free plan holds ten applications and all are in use, so first retire the unused one ([delete-verify-email-check-flow](../../infra/issues/delete-verify-email-check-flow.md), past its 7 days since 2026-12-22): Infra Mint has to delete the application before Infra Apply can make Cued's. Then add Cued's API, `https://cued.jimhillr.com/api`, and application in `infra/src/stacks/mod.rs`, left out of the two Post-Login Actions for management apps: Cued is open to anyone and needs no email in its token.
2. **Open it**: the application's ID in [session.rs](../web/src/session.rs), the host in `infra/src/stacks/zones.rs` ([subdomains](../../standards/docs/subdomains.md)), `DEPLOY_URL` in place of `DEPLOY_PRIVATE`, `AUTHZ_IN_APP_ADMINS = "1"` beside it and `cued/worker` in the `AUTHZ_BOOTSTRAP_ADMIN` list of `.github/workflows/mise-projects.yml`, without which nobody can open the help inbox, and Cued in `PRODUCTS` of [the account service](../../auth_sdk/account_worker/wrangler.toml) with its service binding, without which nobody can delete an account from Cued.
3. **Check it live**: read the sources' own limit pages again ([decision 0001](../docs/decisions/0001-title-data-from-tvmaze-and-wikidata.md#limits)); headers, CSP and TLS; production evals for every `must` requirement (correct the paths in [evals.toml](../evals.toml); CUED-001 to CUED-008, CUED-010, CUED-011, CUED-013 and CUED-014 are behind sign-in, where no test account signs in live, so each gets a `human-check`); redo [threat.toml](../docs/threat.toml), [isolation.md](../docs/isolation.md) and [cost.toml](../docs/cost.toml) with what is live; and take "isn't open to everyone yet" out of the [user guide](../docs/user/README.md).
4. **Preview**: move `phase` in [project.toml](../docs/project.toml) in a `needs-human` PR that lists gates PH-301 to PH-307 with their evidence ([product lifecycle](../../standards/docs/product-lifecycle.md#building-to-preview-the-first-real-users)); Jim approves that move. After it, watch the rows written a day: four people who each reach their own daily limit use up Cued's (threat CUED-T9).

Delete the [starter watchlist files](../watchlist/) once Jim has added them to his own list in the app.
