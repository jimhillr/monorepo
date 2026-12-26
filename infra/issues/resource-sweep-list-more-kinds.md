---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Resources inventory / Phase 3: list every kind live"
order: 20
added: 2026-12-07
---

The weekly resource sweep (`resources.sh sweep`, rules in [resources.md](../../standards/docs/resources.md)) lists Pages, Workers, crons, D1, KV, queues, DNS, branches, releases and caches. Pane's [Resources page](../../pane/web/src/resources.rs) shows everything else the repo declares as "Not checked": R2 buckets, Durable Object classes, Cloudflare Access applications and service tokens, Web Analytics sites, Auth0 clients and actions, GitHub Apps and repository settings, GitLab projects. Add each kind the read-only tokens can list to `live.json` with the same names pane and `resources.sh claims` use (`<worker>/<class>` for a Durable Object), add it to `SWEEP_KINDS` in the script and in [pane_model::resources](../../pane/model/src/resources.rs), and list the kinds a token can't read as `unlisted` with why. Do it in Rust as part of porting the script ([port-python-in-tooling.md](../../standards/issues/port-python-in-tooling.md)).
