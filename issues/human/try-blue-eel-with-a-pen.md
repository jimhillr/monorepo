---
id: HUM-MWK1
project: sparkhill
added: 2026-12-30
unblocks: Blue Eel's pen tracing counted as done on real tablets (SPRK-007), before the tablet apps are released
runbook: standards/docs/runbooks/try-blue-eel-with-a-pen.md
---

## Requirement

Trace a few letters on blue-eel.jimhillr.com with an Apple Pencil on a real iPad and with a pen on a real Android tablet, with a hand resting on the screen, and say in a thread whether only the pen drew (about 5 minutes on each).

## Why it can't be automated

The Playwright tests (sparkhill/blue_eel/e2e/pen.spec.ts) make up the pen's events, since nothing free sends a real pen's to Safari or to Chrome on Android. Only a person with the tablet, its pen and a hand to rest can show that real ones come the same way.

## Runbook

[Try Blue Eel with a pen on a tablet](../../standards/docs/runbooks/try-blue-eel-with-a-pen.md)
