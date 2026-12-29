---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Copyright on every site and product"
order: 80
added: 2026-12-28
---

Show the copyright line in the footer of every page of sponsor.jimhillr.com ([rules](../../standards/docs/copyright.md)). The Worker writes each page as it is asked for, so `page` in [pages.rs](../src/pages.rs) takes the year from the Worker's clock: `design_system_copyright::html(year_at(seconds))`.
