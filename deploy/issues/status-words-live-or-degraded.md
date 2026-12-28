---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Status endpoints / Phase 2: status crate"
order: 25
added: 2026-12-28
---

Finish [security rule 12](../../standards/docs/security.md#rules) (public answers say `live` or `degraded`, never why) where nothing leaks a cause today but the words differ. (1) These answer `ok` or `failed`, and some a `checks` list with one entry: [`deploy/service`](../service/src/status.rs), [`operate/events`](../../operate/events/src/status.rs), [`operate/job_runner`](../../operate/job_runner/src/glue.rs) and its [container](../../operate/job_runner/container/src/http.rs), [`forge/probe`](../../forge/probe/src/glue.rs), [`forge/merger`](../../forge/merger/src/lib.rs), [`forge/reviewer`](../../forge/reviewer/src/glue.rs), [`secrets/service`](../../secrets/service/src/glue.rs), Bear Down's [odds container](../../bear_down/cli/src/compute/http.rs), [`me`](../../me/src/site.rs) (with its `live-readyz` eval) and [`jimhillr/www`](../../jimhillr/www/src/site.rs). Best done by moving each to the [status crate](status-endpoints-phase-2-status-crate.md). (2) `operate/job_runner`'s `/infoz` lists its steps and where it checks out from: keep the deploy facts only. (3) `secrets/service` tells a caller of its session routes that `ACCESS_TEAM` and `ACCESS_AUD` aren't set ([`glue_sessions.rs`](../../secrets/service/src/glue_sessions.rs)): answer `unavailable` and log it. (4) `forge/reviewer`'s webhook passes GitHub's own error text back to a signed caller: log it instead. (5) Have the audit fail a public answer that says why, once every Worker uses the crate.
