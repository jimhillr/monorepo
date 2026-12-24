---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

https://sparkhill.jimhillr.com/ answers 200 with an empty page: no title, description, canonical link or `lang`, only a script (and a `<noscript>` refresh) that moves the visitor to `/en-US/`, the one page the site has. Search engines and link previews that read the HTML get nothing at the address people share, and WEB-103 in [web.md](../../standards/docs/web.md) wants other addresses sent to the canonical one with a `301`. Perseus writes that page for its locales, so add a `_redirects` file beside [_headers](../website/_headers) with `/ /en-US/ 301`, copied into the export the same way, and check in [home.spec.ts](../website/e2e/home.spec.ts) that `/` answers `301` to `/en-US/` (or in a cd eval, if the local server does not read `_redirects`). Seen live on 2026-12-24 while checking a Search Console page indexing report for `jimhillr.com` (2026-12-20: 11 indexed, 4 not). The report names no addresses, so this may or may not be one of its two "Page with redirect" pages; after the fix `/` will rightly be listed there.
