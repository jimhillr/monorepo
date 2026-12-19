---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

BEAR-009 (NFC North mode, a could) is shipped (the NFC North tab, decision 0007) but has no eval, so it counts as unknown. `teams.spec.ts` and `playoffs.spec.ts` already show the tab appears only for NFC North teams, but nothing checks the accept line: that the tab reranks and re-explains the games for the four-team goal. Add a Playwright test that opens the NFC North tab and checks the order follows the `nfc_north` swings in the guide and the explanation names the goal, tag it `@req:BEAR-009` (and `@smoke`), and add the eval. Found by the [requirements-reality audit](../docs/audits/2026-12-05-bear_down-requirements-reality.md#4-bear-009-is-shipped-with-no-eval).
