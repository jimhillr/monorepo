---
added: 2026-11-29
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Status endpoints"
order: 10
---

# Status phase 1: static status files for every site

Decision 0002 points 3 and 5. The shared Pages and game deploy tasks write livez, readyz, startupz (each `ok`) and healthz (IETF health JSON with releaseId, deployed_at, run, build dependencies and the browser-side services from the site's config) next to version.json, with `_headers` rules for content type and no-store. The post-deploy check in mise-projects.yml waits on /startupz, then requires /readyz 200 and /healthz releaseId equal to the deployed commit. Needs MR !54 merged.
