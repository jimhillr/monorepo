---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 7: QuickVote"
order: 74
added: 2026-12-23
---

Give the live Worker's `POST /api/feedback` and `POST /api/exposure` ([live/src/fans.rs](../live/src/fans.rs)) `load` evals with the other live routes (`worker = "live"`, `mise run perf` in `bear_down/live`), once [PR 1990](https://github.com/jimhillr/monorepo/pull/1990) has landed the perf setup for this Worker (PERF-101 to PERF-106). `PERF_VARS` there sets `ALLOWED_ORIGIN` to a dead loopback address, so these routes answer 404 as they stand: set it to the run's own `http://127.0.0.1:<port>`, and check the Recorder still reads nothing outside the runner (PERF-107). Load each once with the synthetic header (202, nothing kept) and once kept, expecting `[202, 429]`, since one address gets 5 sends and 30 exposures a minute.
