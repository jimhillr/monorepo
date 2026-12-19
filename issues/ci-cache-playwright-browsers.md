---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

Phase 2 of taking Playwright's installs off the Ubuntu mirror. Phase 1 (2026-12-19) caches `~/.cache/ms-playwright` in [mise-projects.yml](../.github/workflows/mise-projects.yml), keyed on the Playwright version and `PLAYWRIGHT_BROWSERS`, and the `e2e` task in [standards/tasks/dioxus-web.toml](../standards/tasks/dioxus-web.toml) installs system packages only when `ldd` finds a browser missing a library. Chromium-only projects (Blue Eel, Bear Down, pane) should no longer touch the mirror; measure that with `chores forge minutes` over a week of PR CI. Left: the projects that run Firefox and WebKit (cookbook/web, cahokia/web) still need their media libraries from apt, and three other installs still use `--with-deps` on every run: the smoke step in [standards/scripts/evals.sh](../standards/scripts/evals.sh), [sparkhill/website/mise.toml](../sparkhill/website/mise.toml) and [pull-request-review-decks.yml](../.github/workflows/pull-request-review-decks.yml). Move them to the same check, and install whatever packages are still missing from a prebuilt, sha-pinned CI image ([standards decision 0050](../standards/docs/decisions/0050-container-images.md), AGENTS.md "shared CI tools prebuilt, sha-pinned") so no job depends on the mirror. Slow-mirror history: 6 minutes (Blue Eel, 2026-12-08) and 47 minutes before it was cancelled ([run 48099660937](https://github.com/jimhillr/monorepo/actions/runs/48099660937), PR 1301).
