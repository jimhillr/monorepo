---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Side-effect guards / Phase 1: our own code declares its effects"
order: 30
added: 2026-12-19
---

Take `chores` off [standards/effects/baseline.toml](../../standards/effects/baseline.toml): about 400 file, process and environment sites, so group them first (one small module per effect, such as a `git` runner and a repo file reader that every command calls, each with one `#[expect(clippy::disallowed_methods, reason = "...")]`), then run `chores effects --sync` and `mise run ci`. Once the baseline is empty, `chores effects --base` can drop its warning-only list of effectful lines in unchecked projects. Layer 1 of the [side-effect guards plan](../docs/plans/2026-12-side-effect-guards.md#layer-1-our-own-code-declares-its-effects-clippy).
