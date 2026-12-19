---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Rename the folder `sparkhill/blue_eel_manage_worker` to `sparkhill/blue_eel_api` (and its crate and `royalty.toml` name), now that the Worker is `jimhillr-blue-eel-api` on `api.blue-eel.jimhillr.com` and no management app is left (standards decision 0044 item 6). Every path that names it moves in the same PR: the root `mise.toml` project list, `.github/dependabot.yml`, `sparkhill/evals.toml` (`deploy =`), Blue Eel's `# affected-by:` line, `e2e/manage-worker.ts` (rename it `api-worker.ts`), the `include_str!` wire copies in `blue_eel/src`, `auth_sdk/authz/tests/schemas.rs`, the status test's project name and the docs that link the README. No live change: the Worker's name is in `wrangler.toml`, not the folder. Left out of the host move to keep that PR reviewable.
