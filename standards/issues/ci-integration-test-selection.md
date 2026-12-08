---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Design how a project picks the most relevant integration, end-to-end and regression tests when running them all would push its pull request CI past 10 minutes (CI-202 in [ci.md](../docs/ci.md), [decision 0040](../docs/decisions/0040-ci-speed-and-full-suite.md)). Candidates: Playwright's `--only-changed`, tests tagged with the paths they cover, and tests that failed recently first. The run's summary lists what it left out, and main and nightly still run everything. Start with the slowest web projects (`cookbook/web` and `cahokia/web` take 12 to 13 minutes) once the browser cache and prebuilt tools have had their effect, and only if a project is still over 10 minutes.
