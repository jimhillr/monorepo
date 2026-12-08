# forge/reviewer

Webhook-driven Cloudflare Worker (`jimhillr-forge-reviewer`) implementing
[forge decision 0008](../docs/decisions/0008-reviewer-runner-and-private-github.md)
Option A for GitHub App 3 (`jimhillr-reviewer-app`, App ID `6036432`).

It uses **0 Cloudflare Cron Triggers** (keeping the repo at 3 of 3 budgeted)
and **0 GitHub Actions minutes**, so auto-review stays `$0/mo` on Workers Free
even when `jimhillr/monorepo` on GitHub returns to private.

## Routes

- `GET /health` — returns `200 ok` (`{"status":"ok"}`).
- `GET /version.json` — returns `200` JSON with `project`, `commit`,
  `deployed_at`, and `run` from `DEPLOY_*` vars (`Cache-Control: no-store`).
- `POST /v1/webhooks/github` — verifies `X-Hub-Signature-256` (HMAC-SHA256,
  constant-time compare) and evaluates `pull_request` (`opened`, `synchronize`,
  `ready_for_review`, `reopened`, `unlabeled`), `check_suite` (`completed`),
  and `check_run` (`completed`) events.
- `POST /v1/sweep` — authenticated with `Authorization: Bearer <secret>`
  (`SWEEP_SECRET`, or `GITHUB_WEBHOOK_SECRET` when `SWEEP_SECRET` is unset) so
  `forge/merger`'s 2-minute cron triggers a fallback sweep every 10 minutes
  over its `REVIEWER` service binding, without adding a Cron Trigger. A
  sweep skips drafts, ineligible authors and blocking labels from the PR
  list before spending calls (`rules::worth_a_sweep`).

## Auto-Review Scope (Jim, 2026-12-02)

Every check reads [`standards/reviewers.toml`](../../standards/reviewers.toml)
from `main` via [`ci_gate::Policy`](../ci/gate/src/policy.rs) and fails closed
on any error or unknown path:

1. **Common requirements:** PR must be `open`, out of draft, targeting `main`,
   mergeable (not conflicting), free of blocking labels (`needs-human`,
   `human-review`, `cost`, `credential-change`, `security`), have no
   outstanding `CHANGES_REQUESTED` review, have not already been approved by
   `jimhillr-reviewer-app[bot]` on the same `head_sha`, have every latest
   deduplicated check run green (including GitHub Actions `CI result`, ignoring
   superseded cancelled runs), and touch **no** protected domain
   (`requirements`, `cost`, `risk`, `quality`, `credential`, `minting`, or
   `docs`-only).
2. **Agent PRs** (`jimhillr-agt-app[bot]` or `jimhillr-agt`): every changed
   file must be in a product-plane project (`plane = "product"` in its
   `docs/project.toml` on main) only, no protected path, a valid
   `## Attention` section with green tags only, GitHub Actions `PR summary`
   passing, and within the size cap (`<= 100` files, `<= 1500` changed lines,
   matching [`standards/scripts/auto-review.sh`](../../standards/scripts/auto-review.sh)).
3. **Dependabot PRs** (`dependabot[bot]`): exempt from `## Attention` and
   `PR summary`; changed files must be dependency manifests/lockfiles in
   any plane (excluding `credential`,
   `minting`, `risk`, `cost`, `requirements`, and `quality` domains); rejects
   pinned dependencies listed in [`AGENTS.md`](../../AGENTS.md) (`dioxus` in
   `cahokia`, `sycamore` in `sparkhill/website` and `profiles/jimhillr`,
   `terrars` in `infra`); allows **patch and minor bumps only** (rejecting
   major bumps, `0.x` minor bumps and `0.0.x` bumps, and failing closed when
   bumps cannot be parsed). Bumps come from the title, a grouped PR's
   `| Package | From | To |` table and Dependabot's own `Updates ...` lines;
   build metadata such as `+spec-1.1.0` is ignored. The parsing lives in
   [`ci_gate::dependabot`](../ci/gate/src/dependabot.rs), which the gate
   also calls, so every Dependabot PR this Worker approves is one the gate
   counts.

4. **Generated changes** ([forge decision 0010](../docs/decisions/0010-generated-changes.md)):
   from a generator App declared under `[generators.<name>]` in
   `standards/reviewers.toml`, on a `generated/<name>/` branch of this
   repository, with a `Generated-by: <name>` line in the description and
   every commit by the generator and signed with a broker-issued certificate (signature verification is not built yet, so this rule approves nothing today). Every changed file (renames' old names
   included) must be a `.toml`, `.json`, `.jsonl` or `.csv` file under the
   generator's declared globs, within its file and line caps, and `CI
   result` must be green. The check is
   [`ci_gate::generated`](../ci/gate/src/generated.rs), which the gate
   also calls. No generator is declared yet.

Everything else waits for Jim.

## Safety & Fail-Closed Behavior

- If `GITHUB_APP_KEY` or `GITHUB_WEBHOOK_SECRET` is not set, webhook and sweep
  endpoints fail closed with HTTP `503` JSON so the Worker can deploy safely
  before secrets are added.
- `DRY_RUN = "1"` in [`wrangler.toml`](wrangler.toml) evaluates PRs and logs
  decisions without posting GitHub approvals. It is `"0"` (live) since
  2026-12-05 ([#1185](https://github.com/jimhillr/monorepo/pull/1185)), after a
  clean dry run; set it back to `"1"` to stop approvals.
- Signs App JWTs with WebCrypto (`crypto.subtle` RS256) so no Rust `rsa` crate
  is needed. Never logs keys, webhook secrets, or installation tokens.

## Setup

See [App 3: `jimhillr-reviewer` in `forge/docs/runbooks/github-apps.md`](../docs/runbooks/github-apps.md#app-3-jimhillr-reviewer)
for the webhook URL, subscribed events, and Worker secrets (`GITHUB_APP_KEY`,
`GITHUB_WEBHOOK_SECRET`).

Live at <https://jimhillr-forge-reviewer.jim-hill-r.workers.dev/health>.
