---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

Pull request CI installs Playwright and about 180 Ubuntu packages from scratch in every web project's job (`npx playwright install --with-deps` in [standards/tasks/dioxus-web.toml](../standards/tasks/dioxus-web.toml)). On a fast mirror that takes 30 seconds; on a slow one it took 6 minutes (Blue Eel, 2026-12-08 15:33) and 47 minutes before it was cancelled ([run 48099660937](https://github.com/jimhillr/monorepo/actions/runs/48099660937), PR 1301). `PLAYWRIGHT_BROWSERS = "chromium"` already trims Blue Eel, Bear Down and pane. Next: cache `~/.cache/ms-playwright` keyed on the Playwright version, and install the system packages from a cached `.deb` set or a prebuilt, sha-pinned CI image (AGENTS.md "shared CI tools prebuilt, sha-pinned"), so no job depends on the Ubuntu mirror. Measure before and after with `chores forge minutes`.
