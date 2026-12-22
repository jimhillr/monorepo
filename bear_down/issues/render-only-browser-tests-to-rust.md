---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Move the rest of the browser tests in [web/tests](../web/tests) that only read what a page renders, or click and read, to Rust tests on the shared pretend device (E2E-001, [decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md)). The first batch is done: [src/screens.rs](../web/src/screens.rs) renders the guide (with a clock and a live scoreboard) and the schedule on [design_system_pretend_device](../../design_system/pretend_device/README.md), and replaced 21 browser tests (times, playoffs, odds, arms, live scores, live odds, live stakes, week ahead; swing and lean moved whole). Write more the same way, as [Rust tests of a screen](../../standards/docs/testing.md#rust-tests-of-a-screen) shows.

Still to review, spec file by spec file: `accuracy`, `archive` (past weeks and "We said then"), `teams`, `menu`, `standings`, `stats`, `injuries`, `footer`, `support`, `disagree` (the form's words; Send stays a browser test), `live-picture` and `why` (its words; the chevron is computed style). A component that reads the browser (`web_sys`, `js_sys`) needs it passed in, as the guide's clock and A/B arm now are, or read through `crate::window()`, which is `None` off the browser. For each spec file: keep in Playwright what needs a browser (layout and computed style, axe, the content security policy, network flows, `@smoke` tests and one journey per main flow), move the rest, and keep every `@req:<ID>` covered by pointing its eval in [evals.toml](../evals.toml) at the new `cargo` test. Write in the pull request how many browser tests were removed and the `e2e` step's time before and after. Coverage must not fall (COV-002).
