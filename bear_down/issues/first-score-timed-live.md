---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Site-only API protection / First answer before the check"
order: 10
added: 2026-12-29
---

A first visit to Bear Down now gets its live score before the visitor check ([cost decision 0007](../../cost/docs/decisions/0007-first-answer-before-the-visitor-check.md)). Browser tests time it on a stood-in slow phone; the live page hasn't been timed.

1. Once it is deployed, time a first visit (no `bear_down.pass` in the browser) on the live page while a game is on, with PERF-302's slow phone. Expect about 1.4 seconds, and 2.5 at most.
2. Ask Jim to open the page once in a private window on their phone during a game: the score shows at once, and keeps updating after the check.

$0 now, at 5x and at 100x. Under one session.
