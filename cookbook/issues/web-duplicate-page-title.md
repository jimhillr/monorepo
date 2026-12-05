---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every page's title is `CookbookCookbook`, live and in a local release build: `dx bundle` adds `[web.app] title` from `web/Dioxus.toml` to the `<title>` already in `web/index.html`. Keep one source (drop one of the two), then give each route its own title and description with `document::Title` and `document::Meta` (`Pumpkin bread · Cookbook`, WEB-101 in [web.md](../../standards/docs/web.md)). Lighthouse also fails `meta-description` on every page. Evidence in the [web actor report](../docs/audits/2026-11-29-web-live-ux.md).

Done but not landed (2026-12-05): a tested fix with Playwright tests is saved as `/mnt/project-files/cookbook-manage/web-page-titles.patch` in the project files (`git am` on a branch off main). Don't use `document::Title`: Dioxus sets it through `eval`, which the site's CSP refuses, so the title stays empty; the patch sets title and description with `web_sys`.
