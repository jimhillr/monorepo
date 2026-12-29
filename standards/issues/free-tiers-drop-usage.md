---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-29
---

Delete the `usage` command of [free-tiers.sh](../scripts/free-tiers.sh), with the GitHub and daily limits only it reads, and its `test_usage_*` tests in `jimhillr/workflow_tests/tests/free_tier_tests.rs`. Nothing runs it since 2026-12-29: the [job engine](../../operate/job_engine/README.md) reads the same allowances. It stayed because a change to that script makes CI check about 40 projects, so do this in the next pull request that changes the script anyway.
