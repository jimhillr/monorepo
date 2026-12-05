---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every page load logs two 404 errors in the console: `/favicon.ico` (the site has no icon) and `/archive/index.json` (no archive is deployed yet). Add a small Bears-theme favicon (SVG, linked from the head) and, until [archive-build-on-deploy.md](archive-build-on-deploy.md) lands, have the release task write an empty `archive/index.json` (`{"weeks":[]}`) so the page shows no picker without an error. Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
