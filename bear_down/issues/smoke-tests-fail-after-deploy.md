---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

The `@smoke` Playwright tests failed after four bear_down/cloudflare deploys from 2026-12-10 to 2026-12-12: each left a `smoke-bear_down-cloudflare` report (about 55 MB, uploaded only on failure since #1385). Find the failing test in the report of the latest Push Main CI/CD or Nightly CD run and fix the app or the test, so the live site passes its smoke tests and Actions artifact storage stays under its budget (github_artifact_bytes in ../../standards/radar/limits.toml).
