---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

GitHub's git endpoint answered the relay with 429 three times on 2026-12-19 and 12-20 (stops recorded as "429 on a relayed git request"), the first two while paused threads resumed and cloned or fetched through the relay. The third, at 02:43 UTC Dec 20, came on one small push with every other thread paused, so clone volume is not the whole story. Two changes went in: installation tokens are cached instead of minted per request (PR 1762), and plain clones and fetches now go to `FORGE_FETCH` (GitLab), so GitHub's git endpoint only sees pushes. GitHub doesn't document a git-over-HTTPS limit, and Cloudflare Worker egress IPs are shared, so the cause is not proven. Once PR 1761 is live, the next 429 puts the forge's headers (`retry-after`, `x-ratelimit-*`, `x-github-request-id`, `server`, `cf-ray`) and a line of its body in the stop reason, which `/mint` shows to any session. Record the cause here before closing. If pushes alone still hit 429, ask GitHub support with the request ids. Move this to the forge relay with [forge decision 0015](../../forge/docs/decisions/0015-relay-in-forge.md).
