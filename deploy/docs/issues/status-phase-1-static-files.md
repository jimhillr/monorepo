---
added: 2026-11-29
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Status endpoints"
order: 10
---

# Status phase 1: static status files for every site

Decision 0002 points 3, 4 and 6. The shared Pages and game deploy tasks write livez, readyz, startupz (each `ok`), healthz (IETF health JSON, health only) and infoz (commit, deployed_at, run, build dependencies and the browser-side services the site calls) next to version.json, with `_headers` rules for content types and caching (infoz `public, max-age=300`, the rest `no-store`). The post-deploy check in mise-projects.yml waits on /startupz, then requires /infoz to name the deployed commit, /readyz 200 and /healthz not `fail`. Needs MR !54 merged.
