---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 35
added: 2026-12-06
---

Have the domain experts review the 52 letter files on the [contact sheet](../docs/letters.svg) and apply their corrections ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 1: the 'exactly right' step). The files were fitted from one person's recordings, so they carry that hand's wobble (the doubled stem of d, the top of M) and its choices of order and direction, which the curves check will now enforce: for example x's first stroke starts top right, J's hook comes before its bar, and A, B, D, E, M, N, P and R start two strokes at the same point. j's dot was recorded twice and is now once in its file. Waiting on the plan's question 3 (who the experts are). For each correction: edit the file, run UPDATE_LETTER_SHEET=1 cargo test letter_sheet, and on the first one delete the test every_recorded_point_is_held_within_a_unit in tracing/src/letters/tests.rs, which only holds for the fitted set.
