---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

CAHO-006 (the same family tree on web, desktop and mobile) has no eval, so it counts as unknown in coverage, yet the test that proves it already exists three times: `shows_the_shared_family_tree_page` in `web`, `desktop` and `mobile` `src/views/family_tree.rs` renders each app's page and checks it is the shared `ui::FamilyTreePage`. Add a `cargo` eval with that filter (it matches all three by prefix) in stage `ci`. Found by the [requirements-reality audit](../docs/audits/2026-12-05-cahokia-requirements-reality.md#3-caho-006-has-tests-but-no-eval).
