---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-25
---

Add what Bear Down live's `problems` list (`live/src/watch.rs`, pane's **Bear Down live** light) can't see yet. (1) A source that answers but is frozen: scores that don't move while a game is on. Whether `updated_at` moves between scores isn't known: have `reply_check` (`live/src/reply_check.rs`) keep the longest gap between two of its values while a game is on, and pick the limit from a game day. (2) A source that answers with no games on a game day: compare its list with the schedule the site ships. (3) `reply_check`'s counts in the admin's `/api/problems` (in since 2026-12-25): any `unreadable`, `contradictions`, `finals.differ` or `finals.not_adding_up` above 0, or any `unknown` word, is a problem. (4) A light that was red and went green again leaves no trace: keep the last few problems with their times in the `Scoreboard`. (5) Fetches that fail now and then: `scores-late` waits for 5 minutes without a score, and nothing counts single failures or their HTTP status, so on 2026-12-25 `/infoz` couldn't say whether the Bears game's missing score came from them. Add those counts to `/infoz`, by status. (6) Pages that get no scores though the service has them, such as when Cloudflare's check gives a fan no site pass: count passes asked for, refused and given, as totals only. (7) Errors the routes answer are [live-worker-error-signal](live-worker-error-signal.md). Done when each has a test and a row in `live/README.md`.
