---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-25
---

Add what Bear Down live's `problems` list (`live/src/watch.rs`, pane's **Bear Down live** light) can't see yet. (1) A source that answers but is frozen: scores that don't move while a game is on. Whether `updated_at` moves between scores is known only from the [recorded replies](live-recorded-reply-fixture.md); pick the limit from them. (2) A source that answers with no games on a game day: compare its list with the schedule the site ships. (3) `reply_check`'s counts at `/infoz`, once they are in: any above 0 is a problem. (4) A light that was red and went green again leaves no trace: keep the last few problems with their times in the `Scoreboard`. (5) Errors the routes answer are [live-worker-error-signal](live-worker-error-signal.md). Done when each has a test and a row in `live/README.md`.
