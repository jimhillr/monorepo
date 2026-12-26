---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-28
---

Keep cahokia out of search and agent indexes (WEB-104 in [web.md](../../../standards/docs/web.md)): send `X-Robots-Tag: noindex, nofollow` from its `_headers` and ship a `robots.txt` that disallows everything.
