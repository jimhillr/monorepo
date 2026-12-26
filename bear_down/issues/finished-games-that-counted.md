---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-26
---

Once a game that counted toward a magic number is over, Schedule judges it by the odds alone, so it can say "Barely mattered to the Bears" about a result the page told fans to root for. [Decision 0024](../docs/decisions/0024-rules-first-then-ratings-then-odds.md) point 3 says such a game is never "doesn't matter". Keep the side the rules took before the week in the guide's `played` entries (`cli/src/week_ahead.rs`, [rooting-json.md](../docs/rooting-json.md)) and judge the result by it in `web/src/week_final.rs` and `cli/src/places/schedule.rs`.
