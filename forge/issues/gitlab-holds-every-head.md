---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 12
added: 2026-12-21
---

Since the gate stopped speaking git to GitHub ([`github_api.rs`](../merger/src/github_api.rs)), a change whose branch is only on GitHub (the relay sends most new branches there) reaches GitLab by reading it through GitHub's API: one read for each changed directory on both sides and one for each new file. A plain landing fits easily, but a change with many new files or directories can run past the run's subrequest budget (`SUBREQUESTS` in [`land.rs`](../merger/src/land.rs), still the free plan's 50), so GitHub lands it and GitLab waits for a catch-up that reads the same objects again. The other way round, a GitLab-only change that needs more than 40 API calls to make on GitHub is held with GitHub's reason, so main never splits.

Fix: GitLab holds every head. When the relay takes a push for GitHub, it also sends the same pack to the branch on GitLab over git (GitLab's git has no front-door limit on Cloudflare's addresses, and GitLab MR pipelines don't run for a branch with no MR). The gate then reads every head, tree and file from GitLab and makes on GitHub only what is new. Check first whether that push starts any GitLab CI minutes, and whether the relay's `/changes` status should report the copy. Also decide whether the merger's 50-subrequest budget should follow the account's plan (Workers Paid since 2026-12-15) rather than the free plan's.

Cost now, at 5x and at 100x: none in money; one more git push to GitLab for each relay push.
