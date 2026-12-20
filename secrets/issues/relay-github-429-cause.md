---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

GitHub's git endpoint answered the relay with 429 three times on 2026-12-19 and 12-20 (stops recorded as "429 on a relayed git request"), each time while paused threads resumed and cloned or fetched through the relay. Two changes went in: installation tokens are cached instead of minted per request (PR 1762), and plain clones and fetches now go to `FORGE_FETCH` (GitLab), so GitHub's git endpoint only sees pushes. GitHub doesn't document a git-over-HTTPS limit, and Cloudflare Worker egress IPs are shared, so the cause is not proven. Once the relay logs the rate-limit headers (PR 1761), read the next 429's `retry-after`, `x-ratelimit-*` and `x-github-request-id` lines in the Worker logs (scriptName `jimhillr-secrets`) and record the cause here before closing. If pushes alone still hit 429, ask GitHub support with the request ids. Move this to the forge relay with [forge decision 0015](../../forge/docs/decisions/0015-relay-in-forge.md).
