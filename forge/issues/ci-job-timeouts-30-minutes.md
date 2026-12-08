---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

Every CI job gets `timeout-minutes` of 30 or less (CI-103 in [ci.md](../../standards/docs/ci.md), [decision 0040](../../standards/docs/decisions/0040-ci-speed-and-full-suite.md)). PR 1335 set 90 on the `mise-projects.yml` project jobs as a stopgap for the slow Ubuntu mirror; lower it to 30 once the Playwright browser cache ([issue](../../issues/ci-cache-playwright-browsers.md)) keeps installs off the mirror, and give every other job in `.github/workflows/` and GitLab's `checks.yml` a limit. Nightly CI's longest job took 31 minutes on 2026-12-08, so split or speed it up first. Then add a `chores` check, run by the audit, that fails a workflow job with no `timeout-minutes` or one over 30.
