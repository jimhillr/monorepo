---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 96
added: 2026-12-08
---

The new ideal letter set (tracing/ideal-letters/, drawn from design.txt, lettering version ideal 1.0) is drawn on the guide lines, so tracings made from the traced letters (the [scorecard](../docs/tracing-scorecard.md)'s made-up cases, column "`curves` on ideal letters") often fall outside the curves check's size band against it: j fails even traced exactly (its traced tail stops at 127, the ideal one at the beard line), 13 letters fail at 80% size and 10 pass at 135%, and an r passes as a v. A learner traces the letters the demonstration shows, so this only matters once the experts pick a set: then make the scorecard's cases from the chosen set's own letters (tracing_scorecard/cases.rs), or tune design.txt's widths, and pin the result as the traced set is pinned (the_curves_check_gets_every_settled_case_right).
