---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Five Blue Eel requirements describe screens or names the redesign retired, while their tests already check the new ones: SPRK-010 says "a menu button at the top left" opens the levels and "a button at the top right opens a settings panel" with Save; since decision 0007 a wide screen shows the left bar as a rail with no menu button, and Practice settings is a page at /settings (`e2e/settings.spec.ts`). SPRK-015 and SPRK-016 say "the management app", which is now the experts' pages inside Blue Eel at /experts (standards decision 0044; manage.blue-eel no longer answers), and SPRK-015 doesn't mention the admin's flags page or Ask to join. SPRK-017 says a share never carries "the learner's name", but the expert sees the nickname the guardian gave (`docs/privacy/consent-form.txt`: "They also see the learner's nickname"); say "the device's Student name" and that the nickname is shown. SPRK-007 says the manifest "opens full screen", but it is `display: standalone` (which the eval checks). Rewrite those accept lines to match the app, keeping the IDs and priorities. Jim approves requirement changes. Found by the blueeel actor ([report](../docs/audits/2026-12-23-blueeel-requirements-reality.md)).
