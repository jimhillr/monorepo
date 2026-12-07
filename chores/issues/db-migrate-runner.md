---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Add `chores db migrate` and `chores db check` on rusqlite (bundled), as [decision 0038](../../standards/docs/decisions/0038-database-migrations.md) says. `migrate --project <p> --db <file>` applies <p>/migrations/NNNN_name.sql in Wrangler's order to a SQLite file and records them in a d1_migrations table with Wrangler's columns. `check` applies every project's migrations to an in-memory SQLite and fails a change that edits, deletes or renumbers a migration already on main, or uses BEGIN/COMMIT; wire it into the audit for changed projects. Done when tofu_state and forge/gate pass and a test applies the same folder with wrangler --local and the runner and compares d1_migrations.
