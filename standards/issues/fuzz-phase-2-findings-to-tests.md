---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Fuzz testing / Phase 2: findings to tests, results and badge"
order: 20
added: 2026-12-09
---

Close the loop from a fuzz finding to a unit test ([fuzzing.md](../docs/fuzzing.md) FUZZ-005 to FUZZ-007, [decision 0041](../docs/decisions/0041-fuzz-testing.md)). `chores fuzz run` writes each run to a `fuzz-results` data branch (`projects/<project>.json`, `history/<yyyy-mm>.jsonl`, `badges/<project>.svg`: targets, hours fuzzed in 30 days, open findings), and SEC-007 in [security.md](../docs/security.md) allows that push, like `coverage-results`. A finding becomes a `fix` issue file in its project (FUZZ-006) carrying the minimized input and the FUZZ-005 checklist (a named unit test asserting the right behavior, the input added to `fuzz/corpus/`); decide whether the weekly quality triage or a `chores fuzz triage` step writes it, without CI writing `main`. Add the badge to each README of a project with targets.
