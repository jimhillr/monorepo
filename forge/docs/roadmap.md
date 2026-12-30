# forge roadmap

Dates are targets, and phase gates are checkable (decision 0001).

## Near term: phases from decision 0001

| Phase | Target | Outcome | Gate to leave it |
| --- | --- | --- | --- |
| 0. Sandbox, nothing can break | Dec 2026 | Inventory. `chores forge render` prototype. Gate Worker running locally. Conformance suite. Diffinery vs Forgejo-on-Flux head to head. R2 locked-backup design. Decisions 0001 and 0002 accepted. | Conformance green on the sandbox. Head-to-head winner chosen. |
| 1. CI defined once | Dec 2026 to Jan 2027 | All CI logic lives in `mise` and `chores`. Generated GitHub, GitLab and third-host YAML. Scanning runs as CI jobs (gitleaks, Semgrep, osv-scanner, Renovate). | Drift check green, and CI identical on two hosts |
| 2. Gate deployed | Jan 2027 | `jimhillr/gate` Worker with D1: signed approvals, write budgets, merge trains, mirroring, and MR import from any host. Replaces auto-review, the jimhillr-reviewer account and the human-review label. Three machine identities, `jimhillr-agt`, `jimhillr-reviewer` and `jimhillr-gate`, the same on every host (decision 0005). | Jim approves the gate deploy as a credential change (decision 0010) |
| 3. Three hosts live | Feb 2027 | Product on the third host (about 150 PRs a day), tech platform on GitLab, dev platform on GitHub (20 a day each). Weekly conformance. Pane light showing which hosts are eligible to be primary. R2 locked backups. | All hosts pass conformance 3 weeks in a row |
| 4. Hardening | Spring 2027 | OIDC token exchange. Break-glass runbook. Restore and failover drills every quarter. | First quarterly drill passes |

## Product-work unblock levels on GitLab, while GitHub is blocked

| Level | Unlocks | Condition |
| --- | --- | --- |
| 0 | Sandbox and patches | None, which is where we are now |
| 1 | Docs, plans and issue-file merges | Cases 1 and 2 pass. Jim is the only Maintainer. |
| 2 | Product code, no deploys | Cases 1 to 7 and 11 pass 3 runs in a row over 24 hours or more. Scans required. Minutes fit. Jim signs off. |
| 3 | Deploys | Level 2 plus case 10 passes. Jim adds Cloudflare tokens as protected variables. |

## Near term: `forge/reviewer` rollout, zero-trust sweep, and observability

[`forge/reviewer`](../reviewer/README.md) implements
[decision 0008](decisions/0008-reviewer-runner-and-private-github.md) Option A
for GitHub App 3 (`jimhillr-reviewer-app`) on Cloudflare Workers Free with **0
extra Cron Triggers** and **0 GitHub Actions minutes**. Live approvals
(`DRY_RUN = "0"`) are active in
[`forge/reviewer/wrangler.toml`](../reviewer/wrangler.toml) since 2026-12-05
([#1185](https://github.com/jimhillr/monorepo/pull/1185)); the remaining
hardening steps are:

1. **Zero-Trust `/v1/sweep` (0 static secrets):** Replace the interim static
   bearer token on `POST /v1/sweep` (`SWEEP_SECRET` and its
   `GITHUB_WEBHOOK_SECRET` fallback in
   [`forge/reviewer/src/glue.rs`](../reviewer/src/glue.rs)) with two
   zero-secret paths:
   - **Cron fallback via Cloudflare Service Binding (`[[services]]`):**
     [`forge/merger`](../merger/wrangler.toml)'s existing cron invokes
     `forge/reviewer` directly over a Worker Service Binding on an
     internal-only route/entrypoint (0 static secrets, 0 extra Cron Triggers,
     `$0/mo`).
   - **Manual operator sweeps via Cloudflare Access:** Protect the public
     `POST /v1/sweep` route with a Cloudflare Access application in `infra`
     (requiring a `credential-change` second approval per
     [decision 0010](../../standards/docs/decisions/0010-credential-second-approval.md))
     and verify `Cf-Access-Jwt-Assertion` via JWKS inside `forge/reviewer`.
   - Remove `SWEEP_SECRET` and the `GITHUB_WEBHOOK_SECRET` bearer fallback so
     `GITHUB_WEBHOOK_SECRET` is used exclusively for GitHub webhook HMAC
     (`X-Hub-Signature-256`) and never saved by a human. Done: the sweep is
     a Workers RPC method with no route, and Jim deleted the `SWEEP_SECRET`
     Worker secrets on 2026-12-19.
   - Tracked in [reviewer-zero-trust-sweep.md](issues/reviewer-zero-trust-sweep.md).
2. **Reviewer observability:** Surface `forge/reviewer`'s last-run and decision
   stats (dry-run vs live approvals, skips, errors) via `/healthz`
   ([deploy decision 0002](../../deploy/docs/decisions/0002-status-endpoints.md),
   mirroring
   [merger-health-shows-last-run.md](issues/merger-health-shows-last-run.md))
   and `pane` / `telemetry` so humans and agents can inspect reviewer behavior
   without digging into 3-day Cloudflare dashboard logs
   ([reviewer-observability-and-health.md](issues/reviewer-observability-and-health.md)).

## Long term: safer landing without rebases

The gate builds one commit, main plus the squashed patch, and pushes it to
both forges, so MR branches are never rebased (Jim, 2026-11-29). Their CI
ran on an older main, so two changes that each pass can break main together.
That is repaired quickly rather than prevented with more checks
([decision 0023](decisions/0023-fix-main-fast-not-more-checks.md)). Jim, 2026-11-30: "Maybe some heuristics around how long the
branch has been deviated from main, or what files are changed compared to
main, etc..." Epic `Land safety`, in order:

1. [How far behind](issues/land-safety-divergence-limits.md): record commits
   behind and hours since the base.
2. [File overlap](issues/land-safety-file-overlap.md): the change touches
   files main changed since its base.
3. [Check after an overlapping landing](issues/land-safety-fresh-ci.md): run
   the overlapped projects on main, once.
4. [Repair main fast](issues/land-safety-post-land-checks.md): a broken main
   gets its repair started at once, within 20 minutes in all.

## Long term: return GitHub to a private repository

Jim, 2026-12-02: bring `jimhillr/monorepo` on GitHub back to a **private**
repository once our forge and CI architecture support it without crossing free
limits. Returning to private requires every prerequisite below to hold first:

1. **No anonymous clone or public-API dependencies.** Agent sessions (Claude
   and Antigravity) already clone and push over authenticated HTTPS through
   `chores creds` and `secrets/service` ([decision 0005](decisions/0005-machine-identities.md));
   any remaining unauthenticated reads (such as pane's public GitHub REST
   calls or raw-URL fetches) move behind authenticated Worker routes or
   App tokens first.
2. **Stay inside GitHub Free's private-repo limits.** On a private repo,
   GitHub Free drops from unlimited Actions minutes to **2,000 standard Linux
   minutes a month** ($12 of compute) and **500 MB** of artifact storage
   ([limits.toml](../../standards/radar/limits.toml)). Routine bots and
   scheduled automation — including `jimhillr-reviewer`
   ([decision 0008](decisions/0008-reviewer-runner-and-private-github.md))
   and the landing coordinator ([decision 0007](decisions/0007-gate-pushes-to-both-forges.md)) —
   must run off GitHub Actions (on Cloudflare Workers Free or self-hosted
   runners) so Actions minutes are never burned on polling.
3. **CI capacity without paid Actions minutes.** Either trim GitHub Actions
   PR CI to stay under 2,000 minutes a month or move CI execution onto
   forge-independent runners we control (below).
4. **Verify private-repo feature differences.** Confirm rulesets, branch
   protection, Dependabot, and code scanning behavior on GitHub Free private
   repos (or replace with CI-based scans from Phase 1) before flipping
   visibility.

The plan that gets us there, measured on 2026-12-06, is
[plans/2026-12-private-github.md](plans/2026-12-private-github.md)
([decision 0009](decisions/0009-private-github.md)), epic `Private GitHub`
in [forge/issues/](../issues/).

## Aspirational: CI independent of any forge

Jim, 2026-11-30: "our long term vision should just include running ci in
such a way that it's independent of forge." Runners we control run the same
jobs for a change on either forge and post results to both
([issue](issues/forge-independent-ci.md)). Not scheduled.

## Ten-year hosting path (decision 0002)

| Years | Hosting | Trigger to move on |
| --- | --- | --- |
| 0 to 1 | FluxCloud shared compute (approved vendor, 2026-11-28) for the third host, unless Diffinery on Cloudflare wins phase 0 | Monthly hosting spend over $100, or two products with revenue |
| 1 to 3 | Our own FluxNodes (Cumulus or Nimbus) in a colo, with apps pinned to them by scoped deployment | Cloud and hosting spend over about $20k a month, or a 5-year buy-versus-rent case |
| 3 to 10 | An Oxide rack in a colo, with FluxNodes running as VMs and Cloudflare at the edge | Re-check at year 3 whether Flux still adds value on owned hardware |

## Watch list

- Entire (agent-native forge from the former GitHub CEO, launched Oct 2026): a candidate fourth public host once its pricing and bot terms are clear.
- Forgejo federation (ForgeFed), Radicle, Tangled: revisit yearly.

## The merge gate

The merge gate's own roadmap, six phases from "only the gate writes main"
to a third forge and batching, is in
[plans/2026-12-merge-gate-roadmap.md](plans/2026-12-merge-gate-roadmap.md),
after a [review of other merge queues](research/2026-12-merge-queues-compared.md).
It moves `Land safety` above from long term to its phase 4.
