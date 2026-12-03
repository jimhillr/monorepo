---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every page's title is `CookbookCookbook`, live and in a local release build: `dx bundle` adds `[web.app] title` from `web/Dioxus.toml` to the `<title>` already in `web/index.html`. Keep one source (drop one of the two), then give each route its own title and description with `document::Title` and `document::Meta` (`Pumpkin bread · Cookbook`, WEB-101 in [web.md](../../standards/docs/web.md)). Lighthouse also fails `meta-description` on every page. Evidence in the [web actor report](../docs/audits/2026-11-29-web-live-ux.md).
