---
kind: todo
priority: priority
tags: [agent-generated]
epic: Exact clinching
order: 20
blocked_by: [bear_down/issues/exact-1-certificates-and-a-checker.md]
added: 2026-12-26
---

The ground truth in point 6 of [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md). For the last week of every season from 2002 (without 2022), play all 3^16 finishes through the standings code and compare every claim about every team with what the finishes show: clinched, out of reach, wins needed, each magic number valid and tight. Run it weekly from the repo on the job runner (about 3 minutes a season on one core, no hidden cron), and a no-ties version (65,536 finishes) on pull requests. Add Lemmas 1 to 6 and Theorem A as tests against the same finishes: a points-only game never changes a value, a margin's range holds, and a team's own better result never lowers its value. Keep the Rams, Seahawks and 49ers season from point 3, where a rival's loss costs a division, as a named test. Cover early and mid season too (point 11): every finish of made-up short seasons in which all 32 teams start 0-0 (one game a team, and two games a team in one conference); random finishes in every week, 1 to 18, of each season; and real seasons played forward, so a fact proven in one week holds after the real results of every later week and agrees with the real seeds at the end. Any difference is a failing test with the finish inline (FV-007).
