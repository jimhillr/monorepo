---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Copyright on every site and product"
order: 10
added: 2026-12-28
---

Show the copyright line in the footer of every page of www.jimhillr.com ([rules](../../standards/docs/copyright.md)). Prerender it with `design_system_copyright::html(this_year())` in `Footer` ([pages.rs](../www/src/pages.rs)), and have the edge Worker pass each page it rewrites through `with_year` ([edge.rs](../www_worker/src/edge.rs)), so the year is right with no script and no deploy. Test both, and add it to the live checks.
