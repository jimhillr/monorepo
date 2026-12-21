---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-21
---

Move Blue Eel's pretend device ([test_device.rs](../../sparkhill/blue_eel/src/test_device.rs) and [test_targets.rs](../../sparkhill/blue_eel/src/test_targets.rs), 313 lines) into a shared test crate beside [design_system/dioxus](../dioxus), used only as a dev-dependency: a screen run in Dioxus's `VirtualDom` with no browser, its JavaScript answered from a table, its buttons pressed and fields filled by their words, and the rendered markup readable by role and name so a Rust test reads like the Playwright test it replaces. Blue Eel switches to the crate with no change to its 257 tests. Add a short guide to [testing.md](../../standards/docs/testing.md#rust-tests-of-a-screen) with one example each of render, press, fill and saved state. The crate must build against every Dioxus version our apps pin; say in its README which internals it leans on (the event converter, the `Document` trait) so a Dioxus upgrade knows where to look. [Decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md) point 2; [research](../../standards/docs/research/2026-12-e2e-ui-testing.md).
