---
id: HUM-J8TQ
project: sparkhill
added: 2026-12-30
unblocks: Blue Eel's zoom counted as done on real phones (SPRK-007)
runbook: standards/docs/runbooks/try-blue-eel-zoom-on-a-phone.md
---

## Requirement

On an Android phone, spread two fingers on Blue Eel's writing area and on the words above it, and say in a thread whether only the words zoomed and whether you could zoom back out (about 2 minutes). An iPhone needs the same try; HUM-8HB7 (check-blue-eel-touch-on-iphone) covers that one.

## Why it can't be automated

The Playwright tests (sparkhill/blue_eel/e2e/zoom.spec.ts) pinch in Chromium with made-up touches. Only a person with a phone in hand can put two real fingers on it.

## Runbook

[Try zooming Blue Eel on a phone](../../standards/docs/runbooks/try-blue-eel-zoom-on-a-phone.md)
