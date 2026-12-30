---
id: HUM-8HB7
project: sparkhill
added: 2026-12-21
unblocks: "Blue Eel touch tracing counted as done on Apple devices (SPRK-007)"
runbook: standards/docs/runbooks/check-blue-eel-touch-on-iphone.md
---

## Requirement

Trace a few letters on blue-eel.jimhillr.com with a finger on a real iPhone or iPad, with a palm resting on the screen before the finger and while it draws, and say in a thread whether only the finger drew and whether the writing area stayed the same size under two fingers. The Playwright tests (sparkhill/blue_eel/e2e/touch.spec.ts) prove the rules in Chromium; this checks them in Safari on Apple hardware, which reports touches its own way.

## Why it can't be automated

Nothing free drives Safari on a real iPhone or iPad, and a simulator has no palm. Only a person with the device in hand can rest a palm on it.

## Runbook

[Check Blue Eel tracing by touch on an iPhone or iPad](../../standards/docs/runbooks/check-blue-eel-touch-on-iphone.md)
