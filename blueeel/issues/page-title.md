---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The browser tab for `blueeel` reads "dioxus | ⛺", not "Blue Eel". `blueeel` has no `Dioxus.toml`, so `dx serve` (dioxus-cli 0.6.3, as `mise run dev` runs it) falls back to its default `<title>`; the page sets none of its own (checked in Playwright at 1280 and 390 px wide; screenshots in the audit's inbox folder). Anyone following the [user guide](../docs/user/README.md) sees "dioxus" in the tab and in bookmarks and history. Add `blueeel/Dioxus.toml` with `[web.app] title = "Blue Eel"`, as [cookbook/web/Dioxus.toml](../../cookbook/web/Dioxus.toml) and [cahokia/web/Dioxus.toml](../../cahokia/web/Dioxus.toml) do, and a render or e2e check of the title with [render-tests-not-source-greps](render-tests-not-source-greps.md). Found by [the blueeel user-docs audit](../docs/audits/2026-12-05-blueeel-user-docs.md).
