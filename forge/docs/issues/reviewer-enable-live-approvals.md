---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-03
---

Flip `DRY_RUN = "0"` in [`forge/reviewer/wrangler.toml`](../../reviewer/wrangler.toml) to enable live `jimhillr-reviewer-app[bot]` approvals per [forge decision 0008](../decisions/0008-reviewer-runner-and-private-github.md) and [forge roadmap](../roadmap.md).

**Precondition before opening the PR:** Confirm clean `DRY_RUN = "1"` webhook deliveries in GitHub App Recent Deliveries (`jimhillr-reviewer-app`) and Cloudflare Workers Logs (`jimhillr-forge-reviewer`):
- Valid `X-Hub-Signature-256` verification (HTTP 200 responses, no 401/502/503 errors).
- Accurate `DRY_RUN would approve (...)` decisions on eligible green product-plane `change` PRs and patch/minor Dependabot PRs.
- Accurate `skip (...)` decisions on protected domains, human-review/cost/credential-change PRs, pinned deps, and major/`0.x` bumps.

**Done when:** `DRY_RUN = "0"` is deployed, [`forge/reviewer/README.md`](../../reviewer/README.md) and [`forge/docs/runbooks/github-apps.md`](../runbooks/github-apps.md#app-3-jimhillr-reviewer) reflect live mode, `/version.json` matches `main`, and the first live `jimhillr-reviewer-app[bot]` approval lands cleanly on an eligible PR.
