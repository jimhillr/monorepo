---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 21
added: 2026-12-22
---

Prove the adapter for live scores (`live/src/balldontlie.rs`) against real game days, with no person involved (Jim, 2026-12-25). `live/fixtures/balldontlie-games.json` was written by hand from BALLDONTLIE's docs, and no real reply has been checked against it.

An agent can't read the replies the Worker keeps on a `RECORD_REPLY_DAY` (`live/src/sample.rs`, BEAR-T14): that route wants a site pass, Cloudflare's check gives a headless browser none (tried 2026-12-24), and we don't work around it. So the Worker checks itself: `reply_check` in [/infoz](https://api.bear-down.jimhillr.com/infoz) counts, on every game day, what the adapter understood of each real reply, with no game or score (`live/src/reply_check.rs`; if it isn't in `/infoz` yet, its pull request hasn't landed).

It ran on Friday 2026-12-25, so an agent can do this now. Read on 2026-12-26, after the last game: `unreadable`, `contradictions`, `finals.differ` and `finals.not_adding_up` 0, `unknown` empty, all four states seen, `finals.agree` 4 of 4 finals, and `starts` 248, 729 and 111 seconds. `shapes`: `Final`, `#/# - #:# PM EST`, `#:# - #st`, `#:# - #nd`, `#:# - #rd`, `#:# - #th`, `End of #st`, `End of #nd`, `End of #rd`, `Halftime`. Overtime hasn't been seen. The steps:

1. All is well when `unreadable`, `contradictions`, `finals.differ` and `finals.not_adding_up` are 0, `unknown` is empty, `states` has `scheduled`, `in_progress`, `halftime` and `final`, and `finals.agree` is the number of finals. Fix the adapter for anything else.
2. Write the delay from kickoff to the first "in progress" (`starts`, in seconds) into `docs/live-format.md`.
3. Put the real status texts (`shapes`, digits as `#`) into the hand-written fixture, with one test per state, and say so in `live/fixtures/README.md`.
4. In the same pull request, remove the recording, which nothing needs then: `RECORD_REPLY_DAY`, `live/src/sample.rs`, `/v1/live/samples.json` and BEAR-T14's part about it.
