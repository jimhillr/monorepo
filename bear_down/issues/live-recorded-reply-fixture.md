---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 21
added: 2026-12-22
---

Replace `live/fixtures/balldontlie-games.json`, written by hand from BALLDONTLIE's docs, with real replies the live Worker kept on a game day, and check what `live/src/balldontlie.rs` maps against them, one test per state (scheduled, in progress, halftime, final, and overtime, delayed or postponed if the day had one).

How the replies are kept (Jim's choice of 2026-12-22, `live/src/sample.rs`, threat model BEAR-T14): while `RECORD_REPLY_DAY` in `live/wrangler.toml` names a day, from 10:00 UTC that day to 16:00 UTC the next, the Scoreboard Durable Object keeps the latest reply, one reply per status it hadn't seen yet (at most 24) and when each game first showed each status. `GET https://api.bear-down.jimhillr.com/v1/live/samples.json` answers them to a site pass only; off, it is a 404 and they are deleted. It is set to `2026-12-25`, the Friday of week 16: Packers at Bears (18:00 UTC), Bills at Broncos (21:30 UTC) and Rams at Seahawks (01:15 UTC on Saturday), so read the replies by 16:00 UTC on Saturday 2026-12-26. If that was missed, or a state is still missing, set Sunday 2026-12-27 by PR before 18:00 UTC that day.

Steps, inside the window (by 16:00 UTC the next day):

1. Get a site pass: open `https://bear-down.jimhillr.com/` in a headless browser and read the `token` from the page's own `POST /v1/pass` answer (Turnstile runs there; agents never hold a key).
2. `curl -H "Authorization: Bearer <token>" https://api.bear-down.jimhillr.com/v1/live/samples.json > samples.json` (12 calls a minute per pass is plenty).
3. Commit only the games: the `kept` replies' `data` arrays as fixtures (one file per state, or one reply that has them all), never the pass. Note in `live/fixtures/README.md` the day and time they were kept.
4. Read the `timeline` for the lag: each game's `date` (kickoff) against the `first_seen` of its first `in_progress` status. On 2026-12-13 BALLDONTLIE marked 1 PM games started a few minutes after kickoff, while the page showed "In progress" from its own kickoff clock; write the lag seen into `docs/live-format.md` or the plan.
5. Fix any `status` or `status_state` text the adapter didn't know, and set `RECORD_REPLY_DAY = ""` in the same PR.
