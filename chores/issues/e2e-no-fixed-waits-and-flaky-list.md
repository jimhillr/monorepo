---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Two checks for E2E-005 and E2E-006 ([decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md)). First, a `chores` check in the audit that counts `waitForTimeout` in every Playwright spec and helper and fails when a project's count goes above its baseline in a new `standards/e2e-baseline.toml` (today: cahokia/web 12, cookbook/web 11, sparkhill/blue_eel 8, bear_down/web 3, the rest 0); the baseline only goes down, like `standards/coverage.toml`. Second, read Playwright's JSON report (`target/evals-reports/playwright.json`, already written by the `e2e` task) in Nightly CI and list in the run summary every test whose status is `flaky` (passed on its retry), with its project and file; a test listed twice in seven days becomes a `fix` issue file in its project. Then open one issue per project to replace its fixed waits with waits on what the user would see. [Research](../../standards/docs/research/2026-12-e2e-ui-testing.md#test-hygiene).
