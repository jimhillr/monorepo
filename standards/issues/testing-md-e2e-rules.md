---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-21
---

When Jim accepts [decision 0053](../docs/decisions/0053-e2e-ui-testing.md), set its status to Accepted and put E2E-001 in force in [testing.md](../docs/testing.md#end-to-end-ui-tests-e2e-rules): a browser test only for what a browser must prove, a Rust test for everything else. Add the rule to the `code-review` skill's checklist so a pull request that adds a render-only Playwright test is sent back, and to the `start-a-new-task` skill's testing step. Then close decision 0005's two stale issues, [e2e-task-standards-tasks-dioxus-web](e2e-task-standards-tasks-dioxus-web.md) and [launch-chromium-pixel-5-playwright-projects](launch-chromium-pixel-5-playwright-projects.md), whose design was replaced by `PLAYWRIGHT_CHROMIUM_PATH` and the browser cache, re-check the `ubuntu-24.04` pin in [mise-projects.yml](../../.github/workflows/mise-projects.yml) against Playwright 1.66's supported systems, and add `e2e/**/*.ts` to the Playwright template in [typescript.md](../docs/typescript.md). Background: [the research](../docs/research/2026-12-e2e-ui-testing.md).
