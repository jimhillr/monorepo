---
kind: todo
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 100
added: 2026-12-19
---

Send `If-None-Match` with the last ETag on every GitHub read the relay makes for `/changes` (find the PR, `GET /changes/<branch>`, `/checks`), keeping ETag and body per URL in the isolate or the routes Durable Object. GitHub doesn't count a 304 against the installation's primary limit. GitLab: use its ETag support where it has it, else skip. Why: [rate limit 2026-12-19](../docs/research/2026-12-github-app-rate-limit.md).
