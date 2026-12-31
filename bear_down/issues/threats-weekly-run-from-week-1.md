---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Biggest threats
order: 35
added: 2026-12-30
---

Open the Threats list (BEAR-030) from week 1 with one run a week, not a run in every deploy. Jim, 2026-12-30: "Is hours a problem? What would it cost if we just ran it once a week? No need for realtime updates until the runtime is much lower." Not needed before September 2027; today the list opens with six weeks left (`MOST_WEEKS_LEFT` in `cli/src/threats.rs`) because the deploy works the rows out each time.

What it takes today, all 32 teams on four cores, 2026 season. Measured: 3 minutes 9 seconds before week 13, 1 minute 37 before week 15, 35 seconds before week 17. Estimated as 33 times one team (the ratio measured before week 13): about 10.5 hours before week 1 (one team 18 minutes 54 seconds), 1 hour 40 minutes before week 5 (one team 3 minutes 4 seconds), 18 minutes before week 9 (32 seconds), 5 minutes before week 12 (9 seconds). One run a week for a whole season is about 29 hours of four-core time, 24 of them in weeks 1 to 4. On Cloudflare Containers (`standard-4`, 375 vCPU-minutes a month included in Workers Paid, checked 2026-12-30) that is about $9 a season: about $8 in September, under $1 in October, inside the included amount after. September would pass the $5 alert and stay under the $10 budget. It assumes Cloudflare's cores are as fast as the sandbox's.

The job runner (`operate/job_runner/src/step.rs`) can't hold that as it is: a step takes at most 15 minutes and one runs at a time. A step for each team fits from week 3 (8 minutes a team); weeks 1 and 2 need 19 and 12 minutes a team.

In this order:

1. Do the first way of [threats-3](threats-3-rows-for-every-team-in-ten-minutes.md): the teams of a conference share a game's tables, which don't depend on the team. Measure all 32 before weeks 1, 5, 9 and 13 again. If week 1 comes inside the runner's 15 minutes a step, nothing in the runner changes and most of the $9 goes.
2. Add a job runner step that runs `bear_down threats --site` once a week, on Tuesday after the Monday game, a step for each team or conference if one step is too long, and writes the files where the site reads them (not a deploy). Declare its Container minutes in `operate/docs/cost.toml`. Raise the step limit only if step 1 leaves a team over 15 minutes, and say so in the PR.
3. Take the threats step out of the deploy (`cloudflare/mise.toml`) and `MOST_WEEKS_LEFT` with it, so the list is open all season. The page already says which week the list was worked out before; change "It is worked out again each time the site is built" to say once a week, and the user guide's "opens after week 12" and "updates with each deploy".

The rows mustn't change, nothing is played out at random, and the list stays an estimate in the words of `swing::BASIS`. This replaces [threats-between-deploys](threats-between-deploys.md) until the run is much quicker: Jim wants no real-time updates before then.
