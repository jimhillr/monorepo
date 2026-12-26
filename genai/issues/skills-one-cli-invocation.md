---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

AGENTS.md says "Skills refer to this section [Dev commands] instead of naming commands directly", but four skills spell out CLI invocations, in two shapes: `cargo run --quiet --manifest-path chores/Cargo.toml -- ...` (open-pull-request, start-a-new-task, write-issue) and `cd cost && cargo run -q -p cost_cli -- ...` / `cd evals && cargo run -q -p evals_cli -- ...` (human-issues-digest lines 39, 52, 152, 154), which only works from inside the project. Add one shell function per admin CLI to the Dev commands section (`c()` for chores is already the de facto form), have skills call `chores`, `cost` and `evals` by those names, and drop the per-skill copies, which keeps the skills short. Evidence: [tooling pattern-drift report](../../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 9.
