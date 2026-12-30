---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 4: Stress and judgment"
order: 55
added: 2026-12-29
---

Ten `judge` evals wait for an [agent judge](agent-judge.md) that isn't built, so nothing checks them and neither eval light counts them ([decision 0002](../docs/decisions/0002-two-piles-of-evals.md)). Five are about apps people use, and a person can do each in a few minutes: Cookbook's `recipes-read-as-real` and Blue Eel's `first-session-judged`, `demonstrations-judged`, `tracing-judged` and `progress-judged`. Put them in the human pile: count a `judge` eval with no fresh result as due, write its task from its `rubric` with `evals human-checks due --write`, and record the answer with `evals human-checks answer`, naming the project and eval. Leave out the other five, Cahokia's four and Bogan's one, until people can use what they check. Done when each of the five has a task in `issues/human/` and an "ok" to one takes it off the Human evals light.
