---
kind: todo
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 12
added: 2026-12-21
---

Prove what GitHub's front door keys its git 429 on, so the last hop to GitHub can go back to standard git or stay on REST for a reason we measured ([research](../docs/research/2026-12-git-429-cause.md), asked by Jim on 2026-12-21). Needs Jim's yes first: it is a deliberate exception to rule 2 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md) (no git to github.com from Cloudflare).

Build a small Rust Worker, `forge/probe`, in IaC, with a timer every 10 minutes and one route a session can call through secret management. Each run sends one authenticated `GET /jimhillr/monorepo.git/info/refs?service=git-upload-pack` to github.com with the agent App's token (from secret management over a service binding, never stored) and `User-Agent: git/2`, and writes one row to D1: time, how it was started (timer or request), the Cloudflare site, the outgoing address (from an echo service that is not on Cloudflare), status, whether `x-github-request-id` is present, `retry-after`, and the first 100 characters of the body. Once a day it also stores the headers an outside host receives from the Worker. On a 429 it stops for `Retry-After` (rule 3), and makes one `GET https://api.github.com/rate_limit` to record whether the API door is open from the same address. No request is ever sent without the token; a test checks it. Hard stop after 7 days.

Done when the research has a results section with the table of answers by address, site and trigger, and names which row of its "What the week tells us" table we are in. Then delete the Worker in the same PR, and open the PR that decides the last hop ([github-git-own-address](github-git-own-address.md) or staying on REST).

Cost now: none (about 150 Worker requests and D1 rows a day, inside the free amounts). At 5x and at 100x: the same; it does not grow with use.
