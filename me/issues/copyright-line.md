---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Copyright on every site and product"
order: 20
added: 2026-12-28
---

Show the copyright line in the footer of every page of me.jimhillr.com ([rules](../../standards/docs/copyright.md)). Prerender it with `design_system_copyright::html(this_year())` beside "No cookies, no trackers and no JavaScript on this site." in [pages.rs](../src/pages.rs). The site has no script and no Worker, so its year moves with [the January rebuild](../../deploy/issues/rebuild-static-sites-each-january.md).
