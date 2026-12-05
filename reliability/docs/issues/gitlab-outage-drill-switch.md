---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Drills
order: 10
added: 2026-12-05
---

Build the switches for [drill 0001](../drills/0001-gitlab-outage.md): a `CHAOS_BLOCK` Worker variable in forge/merger, checked by one shared helper before every outbound fetch, with an expiry and fail-open parsing and unit tests for both; `CHAOS_BLOCK = ""` in wrangler.toml; a shared GitHub Actions setup step that maps gitlab.com to 0.0.0.0 while the `JIMHILLR_CHAOS_BLOCK` repository variable names gitlab and has not expired; both listed in standards/settings.toml. Then run the drill once, with Jim, and record the run log.
