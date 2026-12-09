---
id: HUM-HZP3
added: 2026-12-05
unblocks: trust that fans can tell us a verdict is wrong on any team's guide (BEAR-010)
runbook: standards/docs/runbooks/test-bear-down-voting.md
---

## Requirement

Once the fix that keeps feedback sent under Do Not Track is live, send one more real "Disagree? Tell us why" reason on the live Bear Down guide, on a team other than the Bears, with your browser as it is (Do Not Track on is fine), and tell a thread. An agent then confirms it was stored and counted.

Jim's first check, on 2026-12-06 at 23:53 UTC, showed why this is still open: the page thanked him and the telemetry Worker answered 202, but his Android Chrome sends Do Not Track and the Worker dropped every event under it, his reason included. The fix keeps `feedback`, which a fan sends on purpose, and still drops what the page sends by itself.

## Why it can't be automated

It checks what a fan sees in Jim's own browsers and privacy settings, which the automated tests can't: they stub the telemetry Worker, run in one clean Chromium with no privacy settings, and the Worker drops every event an agent or a test sends, so an agent can't send one that counts.

## Runbook

[Test Bear Down fan feedback by hand](../../standards/docs/runbooks/test-bear-down-voting.md)
