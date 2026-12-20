---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 41
added: 2026-12-20
---

Make the CI results ledger tamper-evident ([decision 0017](../docs/decisions/0017-the-gate-starts-the-run-it-trusts.md), later item 2). Chain each stored result to the one before it by hash, countersign the chain head (Ed25519 and ML-DSA-65, as decision 0016 already does per record), and have the gate write the current head into each landing's trailers, so rewriting a result later would need main to change on both forges. Add `chores` verification that walks the chain against main's trailers. Done when the check fails on a ledger with one edited row.
