---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Phase 0"
order: 0
---

# Phase 0: merge gate Worker, local only

Build `jimhillr/gate` (Cloudflare Worker with D1) and run it only under `wrangler dev` against the sandbox. Nothing is deployed in phase 0, and it touches no production secrets.

It must:
- read `reviewers.toml` and the write budgets;
- take webhooks from GitLab, and later the other hosts;
- post the `jimhillr/gate` status;
- record SSH-signed approvals;
- merge trains of up to 10 PRs;
- push main to the mirrors with no force pushes.
