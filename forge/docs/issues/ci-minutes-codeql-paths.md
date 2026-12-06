---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 40
added: 2026-12-06
---

All CodeQL Security Scanning analyses javascript-typescript and actions on every PR push and every push to main (685 runs, 1,834 billed minutes a week) whatever changed. Run it on PRs only when .js, .ts, .mjs, package files or .github/workflows change, keep the weekly scheduled full scan, and check the required-status setup still passes when it is skipped ([CI minutes](../research/2026-12-ci-minutes.md)).
