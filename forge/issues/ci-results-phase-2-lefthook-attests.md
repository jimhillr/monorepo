---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 20
added: 2026-12-20
---

Make lefthook produce author results ([plan](../docs/plans/2026-12-run-ci-once.md) phase 2). `hooks.sh` runs checks in a clean `git worktree` of the commit, records per-check passed, failed or skipped with the reason, and an environment digest (mise tool versions, `rustc -vV`, OS, image digest). `chores ci attest` gets a 15-minute certificate for principal `ci:session:<id>`, signs and posts to the results API. Needs [signing certificates](../../secrets/issues/broker-generator-signing-certs.md) first. Done when a sandbox push posts a result the API verifies and the gate logs it in shadow.
