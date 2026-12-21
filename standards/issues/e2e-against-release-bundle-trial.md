---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Trial, with a report and no rollout ([decision 0053](../docs/decisions/0053-e2e-ui-testing.md) point 8): run Bear Down's browser tests against its release bundle (`mise run release`, prerendered, served as static files by `wrangler dev` or the app's Worker) instead of `dx serve`'s debug build. Today the tests never see the markup, first paint or load speed we ship, and the specs that check those skip themselves without `BASE_URL`. Measure on a CI runner: the release build time against the debug build it replaces, the test time, which skipped tests now run, and whether the bundle can be the one `RELEASE_CACHE` hands to the deploy so it is built once. Write the numbers into [the research page](../docs/research/2026-12-e2e-ui-testing.md) and say whether every app should switch. Do not switch other apps in the same change.
