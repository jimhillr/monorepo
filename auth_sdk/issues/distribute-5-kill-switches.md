---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 150
added: 2026-12-24
---

Distribute, part 5 of [deploy decision 0004](../../deploy/docs/decisions/0004-deploy-deliver-distribute.md), item 15. For each product, list the parts worth a kill switch (Bear Down live scores and odds, the sponsor checkout, Blue Eel sharing by email) and declare each as a `kill-switch` flag: on by default, permanent, turned off on the Flags page with a reason. Turning one off must degrade the page the way design_system decision 0004 (graceful degradation) describes, never break it, and each has a test that proves it. Done when every product's risk file names its kill switches and each has that test.
