---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 178
added: 2026-12-26
---

Finish shrinking a difference to the smallest plan that still shows it. The first cut is built (`av4-parity shrink`, `shrink` in [`parity/src/plan.rs`](../parity/src/plan.rs)): it keeps every data step before the reported step, every change of campaign and the one window visit the step was in, and drops the rest, which cuts a full plan to about a fifth. Still to do: drop the data steps the reported step does not depend on (customers, orders and products it never names), which takes playing the shorter plan again on both programs to check the difference is still there, so it waits for the Windows driver. Then keep each shrunk plan that showed a real bug in the port in `parity/plans/` as a named test, with the original's recorded results beside it, so CI can play the port against it with no Windows and no demo (the "record once, replay everywhere" part of [side-by-side-parity-with-the-5-12-8-demo.md](side-by-side-parity-with-the-5-12-8-demo.md)).
