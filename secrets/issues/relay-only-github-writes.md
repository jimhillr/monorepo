---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Once the relay has carried a week of pushes and PRs ([forge decision 0014](../../forge/docs/decisions/0014-app-only-push-through-broker.md), decision point 3), stop `POST /mint {"host":"github.com"}` handing sessions a write token: mint a read-only (contents read) token or none, and keep GitLab's service-account token inside secret management too. Then drop `--direct` from `chores creds push|delete|pr` and the github/gitlab credential helpers from `chores creds setup`. A minting change: Jim approves it a second time (standards decision 0010).
