---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 35
added: 2026-12-24
---

Phase 4 of [deploy decision 0005](../../deploy/docs/decisions/0005-safe-to-deliver.md), item 15. Bear Down's live Worker has Workers Logs off on purpose (`bear_down/live/wrangler.toml`: no per-fan logs, decision 0015's "Trust"), so today nothing shows when it starts answering errors. After [answer counts per version](../../telemetry/issues/answer-counts-per-version.md) lands, call the counter from the live Worker and its Durable Object's fetches to the score vendor (count vendor failures as their own route name). Keep Workers Logs off. Check the count against the live Worker's Analytics Engine and request budgets on a game day. Done when a seeded failing route on a local live Worker shows in the counts and a test proves no fan's address, pass or team is in a data point.
