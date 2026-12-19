---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

When a test an eval names is renamed, the eval stops producing results without anyone noticing: `collect` in `cli/src/run.rs` skips an eval with no matching test in a partial run (every CI run on a changed project), and EVL-003 (`matches no test`) is only a warning, so nothing fails. Cahokia's `issuer-trailing-slash` has had no result since 2026-11-30 this way, and `evals check` lists eight more today (bogan's seven, cookbook's `recipe-day-links`). Make EVL-003 an error in `evals check` and `chores evals-check` once those are fixed (as `evl-004-an-error` plans for EVL-004), so a rename breaks the PR that made it. Found by the [cahokia requirements-reality audit](../../cahokia/docs/audits/2026-12-05-cahokia-requirements-reality.md#2-the-issuer-eval-has-not-run-since-2026-11-30).
