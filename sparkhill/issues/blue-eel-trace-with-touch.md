---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-21
---

[SPRK-007](../docs/requirements.md) says learners trace with a finger on a tablet or phone, but [trace.ts](../blue_eel/e2e/trace.ts) draws every stroke with `page.mouse` in Chromium, so the touch path is never tested (E2E-004, [decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md)). Add a touch version of the helper that sends real touch input (in Chromium through a DevTools session's `Input.dispatchTouchEvent`; in WebKit by dispatching pointer events with `pointerType: 'touch'`), and use it in the phone-size project for at least: one letter traced start to finish, a second finger resting on the canvas while tracing (a palm), and a stroke that starts on the canvas and leaves it. Check the page does not scroll or zoom while a stroke is drawn. When [the shared config](../../standards/issues/shared-playwright-config-and-matrix.md) lands, the tracing specs also run in WebKit at iPhone and iPad size in Nightly CI. Then add a line to Blue Eel's user docs or playtest notes saying that a real iPhone or iPad is checked by hand when a touch feature ships, because nothing free automates Safari on a real device ([research](../../standards/docs/research/2026-12-e2e-ui-testing.md#mobile-gaps)).
