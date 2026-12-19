---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

"How to tell us a verdict is wrong" in [the user guide](../docs/user/README.md) tells fans to tap **I disagree with your assessment and would like to say why**, but the button says **Disagree? Tell us why** (`web/src/main.rs`, `disagree::BUTTON`), as the guide's own Getting help section says. Use the real label in that section, and add a check to `web/tests/disagree.spec.ts` (or `cli/src/help.rs`) that the guide names `disagree::BUTTON` exactly, so a relabel updates the guide in the same PR. Found by [the user-docs audit](../docs/audits/2026-12-19-bear_down-user-docs.md).
