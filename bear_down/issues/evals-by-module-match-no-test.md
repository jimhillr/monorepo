---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-25
---

Six of Bear Down's cargo evals match no test (`evals check`, EVL-003, 2026-12-25), so they give their requirements no evidence. A cargo `filter` is compared with the start of a test's own name, never its module path (`cargo_test_matches` in [reports.rs](../../evals/cli/src/reports.rs)), but five name a module: `picked-team-on-the-page` (`screens::teams::`, BEAR-012), `live-score-states-on-the-cards` (`screens::`, BEAR-015), `watch-moved-game-slots` (`watch::slots::`, BEAR-013), `watch-plan-words` (`screens::watch::`, BEAR-013) and `archive-said-then` (`screens::past_weeks::`, BEAR-016). `watch-flex-settled-slots` (BEAR-013) names the middle of `no_game_moves_into_or_out_of_a_slot_a_flex_has_filled` ([flex_risk_tests.rs](../core/src/watch/flex_risk_tests.rs)). Point each at the start of the name of the test that checks its description, splitting an eval where it needs more than one. `page-shows-the-guides-numbers` is also listed, but only because the check reads the escaped quote in [live.spec.ts](../web/tests/live.spec.ts) as part of the title; its runs do match. Found while fixing the same thing in sparkhill; making EVL-003 an error is [its own to-do](../../evals/issues/renamed-test-silently-drops-an-eval.md).
