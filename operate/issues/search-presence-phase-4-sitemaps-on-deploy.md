---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Search presence / Phase 4: sitemaps and IndexNow on deploy"
order: 40
added: 2026-12-20
---

On each production deploy of a public site, submit its `sitemap.xml` to
Search Console (sitemaps API) and Bing, and send the changed URLs to
IndexNow; serve the IndexNow key file from each public site (WEB-507 in
[web.md](../../standards/docs/web.md)). Submitting needs write access, so
the deploy uses its own Search Console identity with only that grant,
minted through secret management, never the read-only job identity.
