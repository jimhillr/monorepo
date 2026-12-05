---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Jim's rule that Blue Eel stays analytics-free is written only outside sparkhill (product-lifecycle.md G3, decisions 0018 and 0028, web.md). SPRK-006 says "no sign-in, cookie or third-party script" but never names analytics, so an agent filed `issues/infra-blue-eel-web-analytics.md` to turn Cloudflare Web Analytics on for Blue Eel, and `infra/src/stacks/mod.rs` says Web Analytics "isn't on yet" for `sparkhill_webapp`. This audit's patch deletes that root issue. Still to do: change the infra comment to say Blue Eel never gets Web Analytics (SPRK-006), and add "no analytics, not even Cloudflare's" to SPRK-006's Accept with the reason. SPRK-006 is a must, so the PR needs Jim's review (`must-requirement-changed`). Found by the [docs-truth audit](../docs/audits/2026-11-29-docs-docs-truth.md).
