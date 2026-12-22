---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Move the browser tests in [web/tests](../web/tests) that only read what a page renders, or click and read, to Rust tests on the shared pretend device (E2E-001, [decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md)); the [research](../../standards/docs/research/2026-12-e2e-ui-testing.md) counted about 45 render-only tests here by a rough search. The shared crate is [design_system_pretend_device](../../design_system/pretend_device/README.md); write tests the way [Rust tests of a screen](../../standards/docs/testing.md#rust-tests-of-a-screen) shows. For each spec file: keep in Playwright what needs a browser (layout and computed style, axe, the content security policy, network flows, `@smoke` tests and one journey per main flow), move the rest, and keep every `@req:<ID>` covered by pointing its eval in [evals.toml](../evals.toml) at the new `cargo` test. Write in the pull request how many browser tests were removed and the `e2e` step's time before and after. Coverage must not fall (COV-002).
