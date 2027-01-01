---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Cahokia's eval coverage is 33% (3 of 9 met) partly because CAHO-007 (pan, zoom and focus) has only ci results, so its verdict is 'no production-stage results yet' although the tests would pass on the live site. Tag the CAHO-007 tests in `web/tests/family-tree.spec.ts` that only read the page (drag, buttons, wheel, Fit, click to focus, the Focus on list) `@smoke` so the deploy job runs them against production, and add `cd` to the `pan-zoom-focus-in-browser` eval's stages. Leave the pinch test in ci (it needs a touch emulator). Found by the [requirements-reality audit](../docs/audits/2026-12-05-cahokia-requirements-reality.md#5-coverage-is-stuck-at-33).

In the same PR, make `family-tree-page-live` check the page itself (`body_contains = "Thomas Reed"`) instead of the bundle (`asset_contains`): release now writes each page's words into its HTML (`web/src/site.rs`). A change to `evals.toml` needs a human to approve it, so it was left out of the PR that did that.
