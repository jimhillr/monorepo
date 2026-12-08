---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

The infra test `stacks::tests::web_apps_match_the_pages_projects_in_the_repo` fails on main: `jimhillr/www` (PR #1286) added the `jimhillr-www` Pages project, but `web_apps()` in `infra/src/stacks/` does not list it, so any PR that changes infra code fails `ci (infra)` ([run on #1302](https://github.com/jimhillr/monorepo/pull/1302)). Add the www site to the stack (or exclude it with a reason), and plan it to confirm nothing live changes.
