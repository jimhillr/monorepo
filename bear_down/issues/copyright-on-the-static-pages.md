---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Copyright on every site and product"
order: 50
added: 2026-12-28
---

Bear Down's app footer shows the copyright line, but not every page has that footer. Add it with `design_system_copyright::html(this_year())` to the pages written ahead of time ([chrome.rs](../cli/src/chrome.rs)'s `footer`: help, how we pick, injuries, stats, team pages), to the prerendered front page ([prerender.rs](../cli/src/prerender.rs)) and to the places in the app that show no footer ([rules](../../standards/docs/copyright.md)). The site is rebuilt all season but not all summer, so its static pages also need [the January rebuild](../../deploy/issues/rebuild-static-sites-each-january.md).
