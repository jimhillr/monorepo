---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Add the site to Lighthouse CI (WEB-402) with a lighthouserc.json asserting the WEB-1xx, 2xx and 3xx scores, and to standards/web.toml once that file exists (WEB-401). The site ships no JavaScript and about 480 KB of images, so it should pass with no baseline. Also add @smoke checks if the cd http evals in [evals.toml](../evals.toml) prove too thin.
