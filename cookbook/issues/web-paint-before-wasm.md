---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
replaced_by: [cookbook/issues/web-standard-public-recipes.md]
---

Until the wasm runs, every page is blank: `web/index.html` has only an empty `div#main`, so with JavaScript off (as most crawlers and fetch agents read it) the body has no text at all, and Lighthouse's mobile FCP is 2.6 s (WEB-303 asks for 1.8 s). Before full prerendering lands (`web-standard-public-recipes.md`), put the site's header and a short loading line in `index.html`, styled by a same-origin stylesheet so the CSP holds, and preload the wasm and the main Atkinson Hyperlegible font (WEB-306 in [web.md](../../standards/docs/web.md)). Evidence in the [web actor report](../docs/audits/2026-11-29-web-live-ux.md).

Replaced by [prerendering](web-standard-public-recipes.md); don't build the stopgap.
