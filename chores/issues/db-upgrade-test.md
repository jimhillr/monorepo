---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Extend `chores db check` ([db-migrate-runner.md](db-migrate-runner.md), [decision 0038](../../standards/docs/decisions/0038-database-migrations.md)) to test upgrades, not only a build from empty: for each changed project, build a database from main's migrations plus its committed seed data (`<project>/migrations/fixtures/*.sql`, made up, never real user data), then apply the branch's new migrations. This catches what an empty database hides: a NOT NULL column without a default, a UNIQUE index over existing duplicates, a dropped column still read. Also apply the same folder with `wrangler d1 migrations apply --local` (Miniflare's SQLite) and fail when its schema (`sqlite_schema`) differs from the runner's. Done when tofu_state and forge/gate have fixtures and both paths pass in CI.
