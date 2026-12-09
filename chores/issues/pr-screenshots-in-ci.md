---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

Capture PR screenshots in CI. `chores screenshots` (forge decision 0013, [../../forge/docs/decisions/0013-pr-screenshots.md](../../forge/docs/decisions/0013-pr-screenshots.md)) takes and publishes them by hand: an agent serves the branch, runs `capture` per page and `publish`. Jim (2026-12-09) asked for screenshots on every UI PR, so make CI do it: for each changed project with a web UI, build or serve the branch and `main` on the runner (no load on anything Cloudflare runs, PERF-201), capture the pages the project lists (a `[screenshots]` table of page names and paths in its `docs/project.toml`), and post the before and after table as a job summary or PR comment the agent copies in. Rust only, inside `chores`; reuse `screenshots::capture`. Watch CI minutes (`chores forge minutes`): run only when `is_ui_file` matches.
