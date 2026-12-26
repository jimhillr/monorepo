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
[web.md](../../standards/docs/web.md)). Needs phase 1's read-only access.

The job must know which exclusions are meant, so it files no issue for them. The first report (exported 2026-12-23, data to 2026-12-20: 11 pages indexed, 4 not) gave only counts. These hosts, checked on 2026-12-24, are ours by design and are the likely three of the four (a guess until the job reads the addresses):

- "Page with redirect" (2 pages): `jimhillr.com` to `www` and `app` to `me` are the `Target::Redirect` hosts in [zones.rs](../../infra/src/stacks/zones.rs); every `http://` address goes to `https://` too, and `pane` sends visitors to its sign-in page ([to-do](../../pane/issues/landing-page-no-access-redirect.md)).
- "Blocked by robots.txt" (1 page): `account.jimhillr.com`, the sign-in host, where Auth0 serves `Disallow: /`. It is the only host we found that disallows everything.

The fourth, a canonical Google chose differently, is most likely the sponsor portal, whose pages named their `workers.dev` address until 2026-12-24.
