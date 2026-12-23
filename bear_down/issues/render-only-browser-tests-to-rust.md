---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Move the rest of the browser tests in [web/tests](../web/tests) that only read what a page renders, or click and read, to Rust tests on the shared pretend device (E2E-001, [decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md)). Two batches are done in [src/screens.rs](../web/src/screens.rs): the guide (with a clock and a live scoreboard) and the schedule replaced 21 browser tests; then the menu's links to the static pages, the footer and Support note, How it works' record (`accuracy::HowItWorks`, the record passed in) and Why it matters' words replaced 11 more (`support` moved whole; `menu`, `disagree` and `why` were reviewed and what is left needs a browser: addresses and Back, layout, computed style, `@smoke` and Send). Write more the same way, as [Rust tests of a screen](../../standards/docs/testing.md#rust-tests-of-a-screen) shows.

Still to review, spec file by spec file: `archive` (past weeks and "We said then"), `teams` and `live-picture`. A component that reads the browser (`web_sys`, `js_sys`) or fetches needs it passed in, as the guide's clock and A/B arm and How it works' record now are, or read through `crate::window()`, which is `None` off the browser. For each spec file: keep in Playwright what needs a browser (layout and computed style, axe, the content security policy, network flows, `@smoke` tests and one journey per main flow), move the rest, and keep every `@req:<ID>` covered by pointing its eval in [evals.toml](../evals.toml) at the new `cargo` test. Write in the pull request how many browser tests were removed and the `e2e` step's time before and after. Coverage must not fall (COV-002).
