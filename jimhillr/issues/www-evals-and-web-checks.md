---
kind: todo
priority: priority
tags: [agent-generated]
epic: jimhillr site
order: 30
added: 2026-12-08
blocked_by: [standards/issues/web-standard-phase-1-site-list.md, standards/issues/web-standard-phase-2-lighthouse-ci.md]
---

Run Lighthouse CI on the public jimhillr site ([www](../www/README.md)) within the WEB-3xx budgets, with its entry in `standards/web.toml`, and add its result to JIMH-009 in [evals.toml](../evals.toml). The live checks of every requirement are done ([live.rs](../www/tests/live.rs)); this adds what only a browser measures, such as how soon the page paints on a slow phone. The site has no JavaScript and no timed flow, so it needs no `@perf` test.
