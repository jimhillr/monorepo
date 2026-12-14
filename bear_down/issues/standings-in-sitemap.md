---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-14
---

List the `/standings` page (BEAR-019, [decision 0018](../docs/decisions/0018-what-a-fan-needs-beyond-the-guide.md)) in the `sitemap.xml` and `llms.txt` that `bear_down page --site` writes (`cli/src/page.rs`, WEB-105 and WEB-202 in [web.md](../../standards/docs/web.md)), with its build date as `lastmod`. Left out of the first PR because `page.rs` was being rewritten by the load flicker fix. Done when both files name it and the page tests check it.
