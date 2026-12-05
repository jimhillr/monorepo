---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Jim, 2026-12-05: "The preloading of text in bear down has caused a really nasty on load flicker." Since [#1197](https://github.com/jimhillr/monorepo/pull/1197), `index.html` carries the guide as plain, unstyled HTML (`#prerender`, written by `bear_down page`), and the app removes it once it has drawn its own page, so a visitor sees unstyled text, then a blank moment, then the styled page. Fix it so the first paint is styled and nothing jumps: for example link the theme and page stylesheets from `index.html` so the plain guide is styled from the start and laid out like the app (masthead, cards), keep it until the app's guide has loaded rather than removing it on mount, or swap it in one frame. Keep WEB-201 (content readable with JavaScript off) and check it on a throttled phone profile with a Playwright screenshot sequence.
