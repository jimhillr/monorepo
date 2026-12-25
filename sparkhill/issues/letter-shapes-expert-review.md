---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 35
added: 2026-12-06
---

Have the domain experts review the 52 letter files on the contact sheets, [traced](../docs/letters.svg) and [rigid](../docs/letters-rigid.svg) and [ideal](../docs/letters-ideal.svg), and apply their corrections ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 1: the 'exactly right' step). The files were fitted from one person's recordings, so they carry that hand's wobble (the doubled stem of d, the top of M) and its choices of order and direction, which the curves check will now enforce: for example x's first stroke starts top right, J's hook comes before its bar, and A, B, D, E, M, N, P and R start two strokes at the same point. j's dot was recorded twice and is now once in its file. Waiting on the experts, who join through the app and are asked for this under **Questions** (`letters-newest-version` in [expert-questions.toml](../docs/expert-questions.toml)). For each correction: edit the traced file (or the rigid set's hand list, `tracing/rigid-letters/shapes.txt`, or the ideal set's `tracing/ideal-letters/design.txt`), regenerate the generated sets (UPDATE_RIGID_LETTERS=1 cargo test rigid_letters, UPDATE_IDEAL_LETTERS=1 cargo test ideal_letters), run UPDATE_LETTER_SHEET=1 cargo test letter_sheet, put the result in a new lettering version (`tracing/README.md`, "Adding a lettering version"), and on the first one delete the test every_recorded_point_is_held_within_a_unit in tracing/src/letters/tests.rs, which only holds for the fitted set.
