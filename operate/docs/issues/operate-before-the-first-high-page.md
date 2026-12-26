---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Operate 0005 / Phase 5: high pages"
order: 40
added: 2026-12-26
---

Make a page able to wake Jim before any check may ask for it ([operate decision 0005](../decisions/0005-three-alarm-levels.md), item 15). Nothing is high today, so start this only when a check meets every row of the decision's table for high.

1. A second path that shares nothing with Web Push. PagerDuty Free is recommended ($0, no card; check its limits and terms on its own site first). It is a new vendor: ask Jim to sign it off, with Pushover ($4.99 once, needs a card) as the other choice. It gets a budget file, a radar change and a billing check (RAD-007).
2. A watcher outside Cloudflare that pages through that path when the watchdog hasn't looked for 15 minutes. It is not a job on a forge. A small container on FluxCloud (about $1 a month) is the candidate; price it again then.
3. A drill at an hour Jim picks: a made-up high problem at night, on both paths, timed from the problem to his Acknowledge.
4. Let the audit accept `high`.

Done when the drill woke him and stopping the watchdog in a sandbox paged.
