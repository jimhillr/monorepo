---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 1: shared crate and the jimhillr site"
order: 15
added: 2026-12-12
---

Retire the jimhillr site's old Pages project `jimhillr-www`, now that the Worker `jimhillr-www` ([www_worker](../www_worker/README.md)) serves www.jimhillr.com through a Workers route and nothing links the old copy: Auth0's sign-in page and logo, and the Worker's own `DEPLOY_URL`, name https://www.jimhillr.com, and its workers.dev address is off. The old copy is frozen at its last Pages deploy, so it has no `security.txt` and keeps the live threats light red. Left, following Blue Eel's [PR 2090](https://github.com/jimhillr/monorepo/pull/2090): once that lands, make www's host in [zones.rs](../../infra/src/stacks/zones.rs) a `Target::WorkerRoute`, so its proxied `CNAME` points at the zone's apex and its Pages custom domain goes; turn the `[[keep]]` in [standards/resources.toml](../../standards/resources.toml) into a `[[retired]]` entry so the cleanup workflow deletes the Pages project; and drop the project from [infra/docs/secrets.toml](../../infra/docs/secrets.toml), [docs/threat.toml](../docs/threat.toml), [docs/cost.toml](../docs/cost.toml) and [docs/isolation.md](../docs/isolation.md). Deleting the project can't be undone, so it needs Jim's explicit yes.
