---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Some accept clauses of Blue Eel's musts have no test: SPRK-003 "the missed one returns later" (`a_miss_keeps_the_letter_until_the_retry_limit` checks only that c comes up), SPRK-003 "a missing or extra stroke fails" (no test drops or adds a stroke, such as t without its cross or l with one), SPRK-004 "letters come in Blue Eel's groups, starting b, c, d, f" and "traced right first time 3 times each" (`letters_traced_right_first_time_stabilize_and_open_the_next_batch` checks only b), and SPRK-008 "such a session never changes the learner's saved progress" for a `?practice=` link (no test). Add a cargo test for each in `webapp/src/state.rs`, `tracing_check.rs` and `components/practice.rs`, and a cargo eval for each in `sparkhill/evals.toml`. Found by the requirements actor ([report](../docs/audits/2026-11-29-requirements-requirements-reality.md)).
