---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The web header's Home, About, History and Explore pages (`web/src/views/`) are about the ancient city of Cahokia, not the family tree app, and no requirement covers them. Explore promises 'Virtual tours of Monks Mound', 'Artifact galleries' and 'More features coming soon!', none of which exist or are planned in any issue, and Home says 'Discover your ancestors!' with no link to the tree, which is only reachable from the sidebar. Ask Jim what these pages are for: either drop About, History and Explore and make Home lead to the family tree, or write a requirement for them and remove the promises. Update the user guide's Getting started and `example.spec.ts` to match. Found by the [requirements-reality audit](../docs/audits/2026-12-05-cahokia-requirements-reality.md#4-four-pages-promise-features-that-do-not-exist).
