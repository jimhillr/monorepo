# forge/gate

`jimhillr/gate`, the merge gate from [decision 0001](../docs/decisions/0001-provider-agnostic-processes.md) point 2: a Cloudflare Worker (Rust, `worker` 0.9) with D1.

**Phase 0: local only.** It runs only under `wrangler dev` with a local D1, against the throwaway sandbox `jim.hill.r/forge-sandbox`. Nothing is deployed: `mise run deploy` only says so. Deploying is forge phase 2 and needs Jim's approval as a credential change (decision 0010).

## What it does

- Reads [`../reviewers.toml`](../reviewers.toml), built into the Worker: who holds which review role (decision 0019), which paths need which role, the logins that never count, and the write budgets.
- Takes GitLab webhooks (`POST /v1/webhooks/gitlab`, checked against `GATE_WEBHOOK_SECRET`) and polls every 5 minutes (`POST /v1/poll`, the cron), because a GitLab runner or webhook can't reach a `wrangler dev` in a cloud session.
- Counts approvals. Jim chose "Tap Approve in GitLab" (2026-11-28). An approval counts only if it comes from a reviewer in `reviewers.toml`, is that reviewer's latest approve or unapprove, and was given after the MR's head commit arrived. Machine accounts (`jimhillr-agt`, `project_*` and `group_*` token bots) never count.
- Answers `GET /v1/approved/<project>/<sha>` with the verdict: `approved`, the roles required and missing, which approvals counted, and why the others were ignored.
- Posts the `jimhillr/gate` commit status when the verdict changes, and retries a failed `jimhillr-gate` job once the MR is approved, so nobody has to press Retry.
- Keeps its writes under `gate_writes_per_hour` (20, its share of the 150 an hour), and stops all writes after any 429 until the `stops` row is deleted.

## Why the CI job doesn't call the Worker

The required check was the `jimhillr-gate` job in [`../conformance/gitlab-ci.yml`](../conformance/gitlab-ci.yml), run from forge-ci where a change couldn't edit it; forge decision 0012 retired forge-ci, and the merger Worker now applies the rules itself. It applies the same rule itself, through the API with a read-only token, and fails closed. So the merge block never depends on this Worker being up or reachable. The Worker's status and retries make it smoother, and it's where signed approvals, merge trains and mirroring go in phase 2. `cargo test` fails if the job's `GATE_APPROVERS` drift from the reviewers in `reviewers.toml` who hold every role.

## Run it

```bash
cd forge/gate
mise run dev     # writes .dev.vars from GITLAB_FORGE_SANDBOX_TOKEN, applies the D1 migration, starts wrangler dev on :8787
curl -s localhost:8787/v1/approved/jim.hill.r/forge-sandbox/<sha>
curl -s -X POST localhost:8787/v1/poll
mise run ci      # fmt, clippy, build, tests (rules and the CI drift check run natively)
```

`.dev.vars` is git-ignored and holds the sandbox token and a random webhook secret. It's written by file, never on a command line.
