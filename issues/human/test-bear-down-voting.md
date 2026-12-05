---
added: 2026-12-05
unblocks: trust that fans can vote on any team's verdicts (BEAR-010)
runbook: standards/docs/runbooks/test-bear-down-voting.md
---

## Requirement

Cast a real vote on the live Bear Down guide in a browser that allows it, on the Bears' guide and on another team's, and confirm the page thanks you and the vote is counted. Jim asked for this on 2026-12-05 after not seeing the vote buttons live.

## Why it can't be automated

It checks what a fan sees in Jim's own browsers and privacy settings, which the automated tests can't: they stub the telemetry Worker so they never send a real vote, and run in one clean Chromium with no privacy settings.

## Runbook

[Test Bear Down voting by hand](../../standards/docs/runbooks/test-bear-down-voting.md)
