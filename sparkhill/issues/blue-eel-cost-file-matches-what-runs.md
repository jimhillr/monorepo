---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

[cost.toml](../docs/cost.toml) was last reviewed 2026-12-13 and describes an older Blue Eel. It says Blue Eel "has no server", expects no scheduled job, counts one admin and one expert (50 requests, 5 rows written a day, 2 sign-ins a month), and calls the plan free. Today one Worker serves the app and its API, a job runs every hour (`crons` in [wrangler.toml](../blue_eel_manage_worker/wrangler.toml); the cost check warns about it, COST-007), guardian sign-up is on, and schools, sharing and feedback write to D1. Guardian email is built but off: at its limit of 60 a day it could send about 1,800 of the 3,000 emails a month the whole account has included, shared with sign-in email, so say so before `GUARDIAN_MAIL` is turned on. Done when the numbers match the code, the file covers 5x and 100x, and `cost check` has no COST-007 warning for sparkhill. Found by the cost actor's cost-drift audit of Bear Down and Blue Eel, 2026-12-24.
