---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
replaced_by: [cookbook/issues/web-standard-public-recipes.md]
---

Live, every path answers 200 with the app shell as `text/html`: `/robots.txt`, `/sitemap.xml`, `/llms.txt`, `/version.json` and `/no-such-page` all return the same page, because the Pages build has no `404.html`. Lighthouse reports 14 errors parsing that HTML as `robots.txt`, and `/version.json`, which every deployed app should expose with its SHA and deploy time (Jim, 2026-11-29), is missing. Until the generated files of `web-standard-public-recipes.md` land, ship a static `robots.txt` (the WEB-206 stance), a `404.html` so unknown paths answer 404 (WEB-106) and a `version.json` written at build time, and add an `http` eval in `evals.toml` that `/robots.txt` is `text/plain` and an unknown path is 404. Evidence in the [web actor report](../docs/audits/2026-11-29-web-live-ux.md).

Replaced by [the public recipe pages](web-standard-public-recipes.md), which now include `version.json`; don't build the stopgap.
