---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

No Blue Eel requirement gives a time, so nothing holds its speed (PERF-601). SPRK-001 says "straight away" with no number, and the only budget is `home-page-live`'s `max_ms = 3000` probe, which times the HTML only, not the wasm that draws the page. Add a requirement in `docs/requirements.md` (for example: the home page shows its heading within 2.5 s on a mid-range phone, a tracing is answered within 150 ms of tapping the check, and the first load stays under 600 KB of JavaScript and wasm) and name it from the budgets: Lighthouse assertions for LCP, TBT and `resource-summary` once Lighthouse CI lands (web-standard-phase-2-lighthouse-ci), the timed flow in [blue-eel-timed-tracing-check](blue-eel-timed-tracing-check.md), and a tighter probe (the HTML answered in about 40 ms here). New budgets warn for a week first (PERF-603). Measured today: 353 KB over the wire, 6 requests, LCP 2.88 s, TBT 12-269 ms. Evidence: [the perf-budget audit](../docs/audits/2026-11-29-performance-perf-budget.md).
