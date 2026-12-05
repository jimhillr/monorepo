---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The Perseus website (`sparkhill/website`, deployed by `sparkhill/cloudflare` to `jimhillr-sparkhill.pages.dev`, moving to `sparkhill.jimhillr.com` in the jimhillr.com plan) is live with no requirements and no evals (`docs/requirements.md`: "The Perseus website has no requirements yet"), so nothing checks what it promises and its cd job only runs Blue Eel's evals by mistake. Ask what the site is for, then write its requirements in `docs/requirements.md` with evals (at least an `http` eval with `body_contains` on its server-rendered home page, bound to its own deploy once evals can do that), or record that it is to be retired. Found by the requirements actor ([report](../docs/audits/2026-11-29-requirements-requirements-reality.md)).
