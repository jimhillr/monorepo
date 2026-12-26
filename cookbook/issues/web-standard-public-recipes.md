---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-28
---

Make the public recipe pages meet [web.md](../../standards/docs/web.md): prerender each recipe route at build time so its text is in the HTML (WEB-201), with a title, description, canonical and Open Graph tags (WEB-101 to WEB-108), Recipe JSON-LD (WEB-205), a .md copy per recipe (WEB-203), and a generated sitemap.xml, robots.txt and llms.txt (WEB-105, WEB-202, WEB-206). Missing pages should return 404 (WEB-106), and `/version.json` should give the live SHA and deploy time. Keep the management app private (WEB-104).
