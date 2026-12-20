---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Search presence / Phase 3: index drift"
order: 30
added: 2026-12-20
---

Add `chores search index` (daily job): per public site, inspect every
sitemap URL with Search Console's URL Inspection API (rotate when a site
has more than 2,000 URLs), read the sitemaps' status and Bing's crawl
issues, and compare with the sitemap. File an issue for a URL not
indexed after 14 days, a crawl error, an indexed URL outside any sitemap
(`pages.dev`, `workers.dev`, previews, private hosts) or a canonical
Google chose differently (WEB-508 in
[web.md](../standards/docs/web.md)). Needs phase 1's read-only access.
