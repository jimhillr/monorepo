---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Copyright on every site and product"
order: 90
added: 2026-12-28
---

Show the copyright line in the footer of the sign-in page on account.jimhillr.com ([rules](../../standards/docs/copyright.md)). The page is an Auth0 template ([login_page.html](../src/stacks/login_page.html)): check whether its Liquid can write today's year (`{{ 'now' | date: '%Y' }}`). If it can't, generate the footer from `design_system_copyright::html(this_year())` when the stack is built, and add the page to [the January rebuild](../../deploy/issues/rebuild-static-sites-each-january.md).
