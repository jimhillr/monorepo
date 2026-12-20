---
kind: todo
priority: backlog
tags: [agent-generated]
epic: GitHub App rate limits
order: 20
added: 2026-12-19
---

Threads watch CI with `chores creds change checks`, which reads GitHub each time. Keep each `claude/*` branch's PR number, head SHA and check results in the relay, filled from `pull_request`, `check_run` and `check_suite` webhooks (GitLab: merge request and pipeline hooks), and answer `/changes` reads from it. Fall back to GitHub only when the record is missing or older than 10 minutes. Check first whether the merger's existing webhook route (`POST /v1/webhooks/github`) can forward instead of a second hook. Why: [rate limit 2026-12-19](../docs/research/2026-12-github-app-rate-limit.md).
