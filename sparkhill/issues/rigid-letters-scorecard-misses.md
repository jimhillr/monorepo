---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 97
added: 2026-12-06
---

The rigid letter set (tracing/rigid-letters/, lettering version v1 (rigid), called ideal 1.0 until 2026-12-08) makes the curves check miss a few made-up tracings that pass on the traced set ([scorecard](../docs/tracing-scorecard.md), column "`curves` on v1 (rigid)"): e at 70% and 25 units low passes, c d e S at 120% size fail, and a q passes as an a. They come from circles that can't match the traced letters' tall bowls (e, c, d are smaller than traced; S is smooth). Once the experts say which set they prefer, tune the hand list (tracing/rigid-letters/shapes.txt: anchor points, or O for an oval in place of A) or the curves check's size band, draw the result as a new lettering version, and pin the result in the scorecard's tests as the traced set is pinned (the_curves_check_gets_every_settled_case_right).
