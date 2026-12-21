---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Move the three `ubuntu-24.04` jobs in [mise-projects.yml](../../.github/workflows/mise-projects.yml) to `ubuntu-26.04`, or rewrite their comment. The comment says Playwright 1.57 has no browser builds for 26.04, but the repo is on Playwright 1.66.1, whose `playwright-core` lists `ubuntu26.04-x64` as officially supported, with Chromium, Firefox (the 24.04 build), WebKit (a 26.04 build) and system packages for it (checked 2026-12-21 in the npm package). GitHub's `ubuntu-26.04` runner image is generally available ([changelog](https://github.blog/changelog/2026-09-17-ubuntu-26-generally-available-and-latest-migration)). Before moving: run one web project and the audit job on 26.04, check the browser cache key and apt packages still match, and the CI egress list in [egress.toml](../../forge/ci/egress.toml). Found while putting E2E-001 in force ([decision 0053](../docs/decisions/0053-e2e-ui-testing.md)).
