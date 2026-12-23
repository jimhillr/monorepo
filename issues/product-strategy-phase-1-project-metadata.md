---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Product strategy / Phase 1: project metadata"
order: 10
added: 2026-11-28
---

Build phase 1 of [the product strategy plan](../standards/docs/plans/2026-11-product-strategy.md) (decision 0022): add `docs/project.toml` (`plane`, `kind`, `status`) to every top-level project, with planes from decision 0019 and on hold from `issues/README.md`; a `projects` module and `chores projects` command; PRJ-001 (file missing) and PRJ-002 (unknown key or value) in `mise run //:audit`; "Project metadata" in `standards/docs/documentation.md`. Move the on-hold list out of `issues/README.md`, make `chores user-docs` and `next-task` read `status`, move each project's `standards/user-docs.toml` line into a `[pending] user_docs` entry in its own `project.toml` and delete that file, make `chores/src/planes.rs` (PR 927) use the new `projects` module and delete its `FALLBACK_PRODUCTS` list, and update the review roles phase 1 issue to read tiers from these files.
