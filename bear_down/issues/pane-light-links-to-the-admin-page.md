---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Flags and personas / Phase 7: Bear Down"
order: 73
added: 2026-12-28
---

Make pane's **Bear Down live** light say only how many things are wrong, with a link to `https://bear-down.jimhillr.com/admin`, which lists each one with its fix ([what belongs in pane](../../pane/docs/mission.md#what-belongs-in-pane)). Do it once Jim has signed in there, so the words are never out of reach. The page's address belongs in the live service's `/infoz` (`live/src/glue.rs`), beside `problems`; pane reads it in `pane/cloudflare/src/watched.rs`, which today shows every problem's words. Update [the live README](../live/README.md#what-is-wrong-right-now).
