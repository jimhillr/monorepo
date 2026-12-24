---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Get `operate/job_runner/container` to the 85% line coverage minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)), so the Nightly coverage run doesn't fail on it. It is newer than the last run of 2026-12-20, and measured by hand on 2026-12-24 it was 73.46% (382 of 520 lines), under the old 80% minimum too, so it has no floor in [`standards/coverage.toml`](../../standards/coverage.toml). About 60 more lines get it there.
