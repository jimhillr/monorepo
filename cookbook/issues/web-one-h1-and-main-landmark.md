---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every page has two `<h1>`: the header's `Cookbook` (`web/src/components/header.rs`) and the page's own heading, and no `<main>` landmark: routes render into `div#content`. axe flags `landmark-one-main` and `region` (7 nodes on a recipe page) on phone and desktop. Make the header title a link or plain text (not `h1`), render `Outlet` inside `main`, and add a `footer`, so agents and screen readers get one heading and clean landmarks (WEB-204 in [web.md](../../standards/docs/web.md)). Add an axe check for these to the Playwright tests. Evidence in the [web actor report](../docs/audits/2026-11-29-web-live-ux.md).

Done but not landed (2026-12-05): a tested fix (header name as a link home, routes in `main`, an axe landmarks test) is saved as `/mnt/project-files/cookbook-manage/web-landmarks.patch` in the project files; it applies after `web-page-titles.patch`.
