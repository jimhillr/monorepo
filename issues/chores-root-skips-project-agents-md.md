---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-28
---

`chores` finds the repo root as the nearest folder above the current one that holds `AGENTS.md` and `issues/README.md` (`find_root` in `chores/src/main.rs`). Projects now keep their own `AGENTS.md` ("Docs live in their domains"), and `evals/` also has `issues/README.md`, so running `chores` from inside `evals/` without `--root` would treat `evals/` as the repo root.

Fix: make `find_root` look for the repo's own marker instead (for example the folder holding `.git`, or `AGENTS.md` plus `standards/`), with a test that starts inside `evals/`. Code, so it waits for the GitLab code gate. Until then, pass `--root` when running `chores` from inside a project.
