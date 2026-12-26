---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-26
---

Turn a light red on pane when its own Worker can't read GitHub. From 2026-12-18 to 2026-12-26 every `/api/github/*` route answered 503, because its App ID and key had never been set, and nothing noticed until Jim opened Approve: the `approve-page-live` eval in [evals.toml](../evals.toml) only reads `/version.json`, and the page's tests fake GitHub. Have the Worker mint its read-only token and read one small thing (`src/github_app.rs`), and give the answer to the lights as `src/watched.rs` does for the live products, so a missing or expired key shows as Red with the reason. No new route, and no secret or GitHub text in the answer. Keep the answer for a few minutes: the Health page must not cost a GitHub call per view.

Cost now, at 5x and at 100x: none.
