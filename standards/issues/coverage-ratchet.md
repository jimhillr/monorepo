---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Add COV-002, a coverage ratchet ([ci.md](../docs/ci.md#coverage-cov-002), [decision 0040](../docs/decisions/0040-ci-speed-and-full-suite.md)): `nightly-coverage.yml` compares each project's line coverage with its recorded best on the `coverage-results` branch and warns (`::warning::`) when it falls more than 0.5 points below it, raising the best when coverage goes up. Speed work must not delete or skip tests to go faster (Jim, 2026-12-08: "All unit tests should run without sacrificing code coverage"). Also cover TypeScript and Playwright projects, which COV-001 doesn't measure yet, or say in [testing.md](../docs/testing.md) why not.
