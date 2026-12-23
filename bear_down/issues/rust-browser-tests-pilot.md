---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Pilot moving Bear Down's browser tests from TypeScript Playwright to Rust on [playwright-rs](https://crates.io/crates/playwright-rs), now that the tests that need no browser are Rust tests ([src/screens.rs](../web/src/screens.rs) and [src/screens](../web/src/screens)). The [trial](../../standards/docs/research/2026-12-e2e-ui-testing.md#the-playwright-rs-and-rustwright-trial) ported times.spec.ts and found it works with a 100-line runner. Steps: put that runner in a shared crate next to the pretend device ([design_system/pretend_device](../../design_system/pretend_device/README.md)): one browser per test binary, the desktop and Pixel 5 matrix, retries with a FLAKY line, traces of failed attempts, and starting dx serve; keep the test crate outside bear_down/web so dx serve doesn't rebuild on test edits; then port one spec file a PR, on Skyvern's rustwright where it can (E2E-009) and playwright-rs otherwise, re-checking each matcher against TypeScript's (to_have_text reads innerText, not textContent). Accessibility scans stay in TypeScript until a Rust helper runs axe-core. Done when Bear Down has no package.json, or the pilot stops with a written reason in the research page. Jim decides whether to start it (decision 0053).
