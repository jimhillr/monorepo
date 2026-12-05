---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Decision 0001 point 7 and plan section 5.10 roll back to "the previous version" Cloudflare kept. But Nightly CD republishes every deploying project each night (standards decision 0001 point 8) until the phase 3 reconcile, and phase 2 brings auto-rollback first. So after a bad deploy and one night, the previous Pages deployment or Workers version is a rebuild of the same bad commit, and an auto-rollback to it changes nothing. Say in the plan that rollback picks the newest recorded `version_id` with a lower `seq` that passed its smoke tests (5.3 `complete` already records it), add a conformance case for it, and either move the nightly reconcile into phase 2 or stop Nightly CD from deploying when nothing changed before auto-rollback goes live. Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 5.
