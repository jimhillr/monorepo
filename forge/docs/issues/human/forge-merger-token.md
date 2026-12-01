---
kind: todo
priority: priority
added: 2026-11-29
runbook: forge/docs/runbooks/forge-merger-token.md
---

# Give the forge merger its GitLab merge token

- Owner: Jim
- Added: 2026-11-29 (Jim chose "Yes, build and deploy it now" for the merging gate)
- Priority: high. Until it's done you tap Merge on every MR yourself.
- Requirement:
  - Create the GitLab project access token `forge-gate-merge` (Maintainer, api, 365 days) on `jim.hill.r/monorepo`.
  - Add it as the Secret `MERGE_TOKEN` on the Cloudflare Worker `jimhillr-forge-merger`.
- Why it can't be automated: it's a new Maintainer credential (decision 0010), and agents never see or make token values.
- Runbook: [forge-merger-token.md](../../runbooks/forge-merger-token.md)
