---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Ask Jim to settle a clash between the [roadmap](../docs/roadmap.md)'s decision 1 and step 4 (the management app's server commits curators' saves to a content PR with a GitHub App token) and planes rule 4 (`standards/docs/planes.md`: a product-plane service never calls a dev-plane service; the forge is dev plane). Recommended, $0: the app saves pending changes to its own tenant tables (decision 0021), and a dev-plane job on the forge side pulls them into the one open content MR every few minutes, so no forge token lives in a product Worker. Other choice: a written exception in planes.md for content-as-code saves. Update [manage-content-prs](manage-content-prs.md) with the answer. Found by the [planes actor](../../standards/docs/audits/2026-11-29-planes-decision-drift.md#2-the-cookbook-management-apps-saves-call-the-forge-at-runtime).
