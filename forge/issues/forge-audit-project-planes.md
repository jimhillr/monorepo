---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

The gate reads each project's plane from the `plane` field of its `docs/project.toml` on main ([planes.md](../../standards/docs/planes.md#where-the-labels-live)). A new project without the file is judged in the strictest plane, so it no longer fails at the gate the way operate did in MR !55. But a change that lands a `docs/project.toml` with no `plane`, or a plane `standards/reviewers.toml` doesn't list, makes the gate refuse every later change to that project until another change fixes it. Add an audit check (a `chores` command in `mise run //:audit`, not a new script) that every top-level project folder has a `docs/project.toml` whose `plane` is one of the planes in `standards/reviewers.toml`, so the mistake fails in its own pull request. It can reuse `jimhillr_model::projects_from_files`.
