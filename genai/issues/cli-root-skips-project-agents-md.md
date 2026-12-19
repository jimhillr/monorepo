---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

The genai CLI finds the repo root as the nearest folder holding `AGENTS.md` and `issues/README.md` (`find_root` in [genai/cli/src/repo.rs](../cli/src/repo.rs)). `evals/` has both, so running it from inside `evals/` without `--root` treats `evals/` as the root. `chores` had the same bug and now also requires `standards/docs/` ([chores/src/repo_root.rs](../../chores/src/repo_root.rs)); do the same here, with a test that starts inside a project that has its own `AGENTS.md` and `issues/README.md`.
