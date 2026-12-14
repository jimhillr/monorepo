---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Odds on events / Phase 6: Record keeps the key"
order: 60
added: 2026-12-14
---

Keep each published build's inputs key in the record ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 3). Builds on the inputs key ([inputs.rs](../cli/src/inputs.rs)). Add `inputs` to the `Recorder`'s row in [live/src/record](../live/src/record) (a new migration in [live/migrations](../live/migrations) adding the column; the triggers that refuse updates and deletes stay), and have the `Recorder` add no row when the site names a key it already kept. `bear_down record score` then says, per build, whether a final, a model change or a simulator change moved it, and the page's "How accurate is this?" can group the record by model. Update [rooting-json.md](../docs/rooting-json.md) (The record).
