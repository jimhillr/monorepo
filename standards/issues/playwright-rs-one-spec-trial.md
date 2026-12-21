---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-21
---

Trial, with a report and no rollout ([decision 0053](../docs/decisions/0053-e2e-ui-testing.md) point 8): port one spec that uses a network stub, a fake clock and role locators (Bear Down's [times.spec.ts](../../bear_down/web/tests/times.spec.ts) or Cookbook's [today-link.spec.ts](../../cookbook/web/tests/today-link.spec.ts)) to Rust on [playwright-rs](https://github.com/padamson/playwright-rust), as a `cargo test` in a branch that is not landed. Report in [the research page](../docs/research/2026-12-e2e-ui-testing.md): lines of Rust against lines of TypeScript, what was missing (retrying assertions, clock, trace, video, a report), cold and warm build times, run time against the TypeScript spec, whether the driver download (about 130 MB, with its own Node) works in CI and in a cloud sandbox, and whether the stub could be built from the app's own `serde` types. Also read [rsasaki0109/rustwright](https://github.com/rsasaki0109/rustwright) again and note what changed since v0.1.0. This is the starting point for the June 2027 review in the decision.
