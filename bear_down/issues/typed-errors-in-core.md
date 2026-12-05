---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`bear_down_core` returns `Result<_, String>` from its public API (`Standings::from_season`, `Standings::from_games`, `Schedule::as_of` and more), so `bear_down/web` and `bear_down/cli` can only print the error, never tell 'season too early' from 'unknown team' ([audit](../../standards/docs/audits/2026-11-29-quality-pattern-drift.md), QUAL-207). It already has a good `games::ParseError`; give the other public functions `thiserror` enums the same way. Then move `bear_down/cli` from hand-written `map_err(|error| format!(...))` strings (8 of them in `src/main.rs`) to `anyhow` with `.context()` and `{e:#}` in `main`, like `chores`, `cost` and `threat`.
