---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Give the web build's page what the web standard asks of a public site. `bevy-release.sh web` writes an index.html with only a title, so the site has no meta description (WEB-101), canonical link (WEB-103), robots.txt or sitemap.xml (WEB-105, WEB-206), 404.html (WEB-106: Pages then serves index.html with 200 for any path), Open Graph tags (WEB-108), llms.txt (WEB-202), JSON-LD (WEB-205), favicon, or text about the game in the HTML (WEB-201); the canvas has no accessible name (WEB-204) and the loading state is unstyled text on a page with no header (WEB-306) ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md)). Let a game supply these from its `web/` folder (as `_headers` is today) and add them for controlled_chaos: a short description of the game and how to play in the HTML, an `aria-label` on the canvas, and the files above. controlled_chaos also has no entry in `standards/web.toml` yet (`standards/issues/web-standard-phase-1-site-list.md`).
