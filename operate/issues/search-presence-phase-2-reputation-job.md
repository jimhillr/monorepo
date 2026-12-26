---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Search presence / Phase 2: daily reputation job"
order: 20
added: 2026-12-20
---

Build `chores search reputation` and its job file
`standards/jobs/search-reputation.toml` (daily, on the job engine, operate
decision 0003): for every host in `standards/web.toml`, ask Cloudflare
URL Scanner for its `malicious` and phishing verdicts and run our own
WEB-505 probe (cross-domain sign-in redirect, forms posting off-origin,
open `redirect`/`next`/`return_to` parameters, third-party brand names on
sign-in pages). Write one record per run on the data branch and a pane
scorecard; any flag opens an incident and reaches Jim at once (WEB-503,
WEB-504 in [web.md](../../standards/docs/web.md)). The Google Web Risk seat
stays off until Jim approves a Google Cloud billing account (vendor
register row 24). Never call the Transparency Report's undocumented
status endpoint from the job.
