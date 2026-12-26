---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 1: Trust the green"
order: 12
added: 2026-12-26
---

A project whose `docs/requirements.md` or `evals.toml` doesn't parse vanishes from `verdicts.json` instead of counting against the light, with only a line in a log. On 2026-12-26 that hid pane and av4: the light said 43 projects and there are 45, and none of their results reached it.

1. Fix the two files. `pane/docs/requirements.md` has a `Second pass` list item under PANE-012, which isn't a field (move it into `Why` or `Accept`; Jim approves requirement changes). `av4/evals.toml` has an `[[eval]]` for AVF-125 with only an `id` and a `requirement` (give it its `stages`, `kind` and `filter`, found in the change that added it).
2. In `compute` in `evals/cli/src/store.rs`, list a project that doesn't parse at 0% with a warning and the reason, so it can never look better by breaking. Add a test.
3. Make a malformed file an error in `evals check`, so the audit refuses it. It is only a warning today, which is how both landed.
