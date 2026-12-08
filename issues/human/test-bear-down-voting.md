---
id: HUM-HZP3
added: 2026-12-05
unblocks: trust that fans can tell us a verdict is wrong on any team's guide (BEAR-010)
runbook: standards/docs/runbooks/test-bear-down-voting.md
---

## Requirement

On the live Bear Down guide, send a real "I disagree with your assessment and would like to say why" on the Bears' guide and on another team's, and confirm the page thanks you and the feedback is counted. Jim asked for a live check on 2026-12-05 after not seeing the vote buttons, and the votes were then replaced by this button.

## Why it can't be automated

It checks what a fan sees in Jim's own browsers and privacy settings, which the automated tests can't: they stub the telemetry Worker so they never send real feedback, and run in one clean Chromium with no privacy settings.

## Runbook

[Test Bear Down fan feedback by hand](../../standards/docs/runbooks/test-bear-down-voting.md)
