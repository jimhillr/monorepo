---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Projects first / Phase 2: narrow what is left"
order: 30
added: 2026-12-26
---

Give each repo health check that is about one project a `project` in `standards/repo-health.toml` (Bear Down game day, Bear Down live, Pane redeploy, Fan feedback export), so it shows with that project and not only under Repo-wide ([pane decision 0007](../docs/decisions/0007-projects-first.md), item 5). `chores repo-health` and `pane_model::repo_health::Row` both read the file with unknown fields refused, so add the field to both; `Scope::apply` then keeps a row by its project. Today's roll-up can then count a project's own red check in its light.
