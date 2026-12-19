---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Side-effect guards / Phase 1: our own code declares its effects"
order: 10
added: 2026-12-19
---

Layer 1 of the [side-effect guards plan](../docs/plans/2026-12-side-effect-guards.md#layer-1-our-own-code-declares-its-effects-clippy): a shared `standards/effects/clippy.toml` list of effectful APIs (net, fs, process, env, worker::Fetch, js_sys::Reflect and the other wasm escape hatches), a chores command that copies it into each project's clippy.toml, `#[expect(clippy::disallowed_methods, reason = ...)]` on today's effect sites, and `chores effects --base origin/main` feeding the Security summary job, which labels a PR that adds an effect site needs-human. Warnings first, then errors. Starts after Jim approves the plan.
