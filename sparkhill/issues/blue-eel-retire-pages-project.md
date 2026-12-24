---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 6: Blue Eel"
order: 61
added: 2026-12-23
---

Retire Blue Eel's Pages project `jimhillr-blue-eel` now that the API Worker `jimhillr-blue-eel-api` serves Blue Eel's pages on blue-eel.jimhillr.com through a Workers route (`Target::RoutedTo` in [zones.rs](../../infra/src/stacks/zones.rs), user feedback phase 6), as [jimhillr/issues/www-retire-pages-project.md](../../jimhillr/issues/www-retire-pages-project.md) does for www. First check the route applied: https://blue-eel.jimhillr.com/version.json names `sparkhill/blue_eel_manage_worker`, and Send feedback on that host answers 202. Then, in one PR: move `DEPLOY_URL` (https://blue-eel.jimhillr.com) and `SMOKE_DIR` from [blue_eel_cloudflare/mise.toml](../blue_eel_cloudflare/mise.toml) to [blue_eel_manage_worker/mise.toml](../blue_eel_manage_worker/mise.toml), and the cd evals' `deploy = "blue_eel_cloudflare"` in [evals.toml](../evals.toml) with them; make `blue_eel_cloudflare` build only (no Pages deploy) or fold its release into the Worker project; drop `https://jimhillr-blue-eel.pages.dev` from `LEARNER_ORIGINS` and from the Auth0 product app's origins in [infra/src/stacks/mod.rs](../../infra/src/stacks/mod.rs); have infra forget the host's `CNAME` and Pages custom domain with `removed` blocks (IaC never deletes, IAC-001) and turn `blue-eel` into a Workers custom domain (`Target::Worker`) if still wanted; and turn the Pages project's entry in [standards/resources.toml](../../standards/resources.toml) into a `[[retired]]` one, which needs Jim's approval, so the cleanup workflow deletes it.
