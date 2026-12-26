# Decision drift: secrets

- Actor: secrets
- Audit: decision-drift
- Target: secrets
- Date: 2026-11-29
- Charter: keep secrets out of git and state, every credential minted and rotated on schedule.

## Since last look

First run of the secrets actor, so there is nothing to compare with.
`secrets` was picked because its first service, the `jimhillr-secrets`
broker, went live on 2026-11-29 and nothing has checked it against the
decision that set it up.

## Scope

- Secrets decision 0001, the vision plan, `stance.md`, the roadmap,
  `project.toml`, the README, the user guide and every issue in
  `secrets/docs/issues/`.
- The broker: `secrets/service/src/{policy,github,glue,lib}.rs`,
  `wrangler.toml`, `mise.toml` and its README, and `chores/src/creds.rs`.
- The sources stance.md cites, checked against the repo: repo decisions
  0010 and 0011, `standards/docs/secret-rotation.md`,
  `standards/settings.toml`, `standards/reviewers.toml`,
  `standards/scripts/auto-review.sh`, `infra/scripts/mint.sh`,
  `.github/workflows/infra-mint.yml`, `push-main.yml`,
  `forge/ci/gitlab/{bootstrap,checks}.yml`, `.gitleaks*`, and forge
  decision 0005 (machine identities).
- Every secret name read by a workflow, a GitLab CI file or a Worker
  (`env.secret(...)`), compared with the rotation table.
- Read-only GitLab API calls: the open MRs, and
  `personal_access_tokens/self` for the two GitLab tokens in the cloud
  environment (name, dates and scopes only, never a value).
- Main at b80444a, which GitLab and GitHub both had.

## Findings

### Urgent: the leaked GitLab token is still live

Reported to the coordinator during the run (AUD-006). The
`GITLAB_MONOREPO_TOKEN` in the cloud environment is the project token
`monorepo-agent`, created 2026-11-28 17:46 UTC, expiring 2027-03-31,
scopes `api` and `write_repository`, active and not revoked. That is the
token
[rotate-gitlab-monorepo-token.md](../../../forge/docs/issues/human/rotate-gitlab-monorepo-token.md)
says leaked into a session log on 2026-11-28 (it gives the old expiry as
2027-03-31). Jim's human task already covers the fix, so no new issue.

### 1. Broker changes skip the second approval

Plan 4.7 (row 1: "Deploying the broker needs the credential root") and
decision 0001's downsides ("Changes to it are `minting` changes under
decision 0010") say no routine merge can change the broker. Today one can:
`secrets/service/**` and `chores/src/creds.rs` match no `credential` or
`minting` path in `standards/reviewers.toml` (only `infra/**`,
`tofu_state/**`, `**/secrets.toml`, `mint.sh`, `infra-mint.yml` and
`reviewers.toml` do), they aren't in `BLOCK_PATHS` in `auto-review.sh`, and
`push-main.yml` runs `mise run deploy` (`wrangler deploy`) for
`secrets/service` with the routine `jimhillr-deploy` token. A change to
`agent_token_request()` in `github.rs` that widened the App token's
permissions would deploy on merge. Jim approves every dev-plane change
today, so the gap is in the rules rather than open in practice. The
decision is right; the paths should change.
Issue: [service-changes-are-minting-changes.md](../issues/service-changes-are-minting-changes.md).

### 2. The rotation table misses live secrets

AGENTS.md says a PR that adds a long-lived secret adds its row. Missing:

- `GITLAB_FORGE_SANDBOX_TOKEN` (cloud environment; `forge-sandbox-agent`,
  expires 2026-12-28): no row.
- `GATE_READ_TOKEN` (a GitLab CI variable `forge/ci/gitlab/bootstrap.yml`
  reads): no row, no settings check.
- The broker's `AGENT_KEY` and the App private keys: the rows say a
  settings check is "added with the first key". The broker is live, and
  `settings.toml` has no rotation check for them and no entry for the
  broker's hand-set Worker secrets.
- `GITLAB_MONOREPO_TOKEN`: the row says it expires after 30 days. The live
  one expires 2027-03-31.

Issue: [rotation-table-missing-live-secrets.md](../issues/rotation-table-missing-live-secrets.md).

### 3. Roots are Worker secrets, not Secrets Store

Decision 0001 point 2, plan 4.5 and forge decision 0005 point 6 ("live only
in the broker's Secrets Store ... never in ... an env var") hold the App
keys in Secrets Store. `glue.rs` reads `GITHUB_APP_KEY` and `AGENT_KEY`
with `env.secret(...)`, which are plain Worker secrets: the plan's
fallback, option C. The rotation table's "Where" says Secrets Store. The
built version is fine for a first slice. The decision should say so, or
the code should bind from Secrets Store.
Issue: [service-roots-not-in-secrets-store.md](../issues/service-roots-not-in-secrets-store.md).

### 4. The broker has no audit log or alerts

The plan promises every mint logged (4.1 step 5, 4.6, "an audit log pane
can show"), the write budgets enforced before minting (4.8 point 2), and a
page to Jim on unusual use (4.7, 4.8 point 4). The broker has
`console_log!` lines only, one cap of 30 mints an hour per host shared by
every session, and no alerts. All sessions share one `AGENT_KEY`, so a
mint can't be traced to a session, and anyone holding the key can `/stop`
minting for an hour. `/stop` also accepts any host string. That's a
reasonable first slice, but the plan should say which controls wait.
Issue: [service-audit-log-and-alerts.md](../issues/service-audit-log-and-alerts.md).

### 5. Tokens on command lines

Stance rule 8 says a token is never passed on a command line. There are
11 `curl -H "...$TOKEN"` or `-u "...:$PASSWORD"` calls in 7 files:
`all-retire-resources.yml` (2), `forge/ci/gitlab/bootstrap.yml` (2),
`infra/scripts/mint.sh` line 180 (the bootstrap credential itself),
`standards/scripts/feedback.sh`, `standards/scripts/free-tiers.sh` (2) and
`tofu_state/scripts/origin.sh` and `smoke.sh` (3). `chores creds` already
does it right (`curl -K -`, config on stdin). No check enforces the rule;
forge's identities phase 2 issue adds one for `chores creds` only.
Issue: [tokens-off-the-command-line.md](../issues/tokens-off-the-command-line.md).

### 6. chores creds caches tokens on disk

Stance rule 8 also says a token is never written to a file. `chores creds`
caches each minted GitHub token in `~/.cache/jimhillr/creds/github.com.json`
(0600) for 50 minutes. That's a sensible design for a 1-hour token, so the
rule should change, not the code. One small code fix: the mode is only set
when the file is created.
Issue: [creds-cache-vs-stance-rule-8.md](../issues/creds-cache-vs-stance-rule-8.md).

### 7. The stance page is a day stale

`stance.md` (as of 2026-11-28) says all values live in GitHub, "which is
suspended, so none of them can be read or rotated". GitHub is in use again
through Apps. Its holder table misses the broker's Worker secrets, the
merger's `MERGE_TOKEN`, GitLab CI variables and `JIMHILLR_AGENT_KEY`. It
says `REVIEWER_TOKEN` is "being retired with the gate", but decision 0005
makes the reviewer an App. It has no rule for decision 0005 point 6. The
user guide's "Where a job may run" says to look up `secrets.toml`, which
doesn't exist yet.
Issue: [stance-refresh-after-identities.md](../issues/stance-refresh-after-identities.md).

### 8. The roadmap doesn't show the live slice

The roadmap puts agent sessions in phase 2, after phase 0 (`secrets.toml`
and its lint) and phase 1 (OIDC broker under `wrangler dev`). The GitHub
part of phase 2's agent-session work shipped first, in MR !61. Neither
phase 0 nor 1 has started. `project.toml` still says `status =
"phase-0"`, the README says the broker "will be" a service, and
`secrets-phase-2-agent-sessions.md` reads as unstarted.
Issue: [roadmap-records-service-slice.md](../issues/roadmap-records-service-slice.md).

## Smaller notes

- Repo decisions 0010 and 0011 match the code: `infra-mint.yml` runs in
  `infra-credentials` and checks that the environment waited, and
  `mint.sh` pipes every value into `gh secret set` on stdin.
- SEC-001 runs on both forges: gitleaks in GitHub PR CI, the weekly
  history scan, and the `gitleaks` job in `forge/ci/gitlab/checks.yml`.
  `.gitleaksignore` holds no fingerprints.
- No token is put in a git remote URL anywhere in the repo (rule 13).
- A pattern search of the tree for GitLab, GitHub, AWS, Slack and
  private-key formats found only test fixtures
  (`royalty/model/src/secrets.rs`, `secrets/service/src/github.rs`).
- The cloud environment holds `AGENT_KEY` but `chores creds` reads
  `JIMHILLR_AGENT_KEY`, so in this session `chores creds` would fail.
  MR !72 reads both.
- The cloud environment also holds `AWS_ACCESS_KEY_ID`,
  `AWS_SECRET_ACCESS_KEY` and `CLOUDSDK_AUTH_ACCESS_TOKEN`. They are
  probably set by the platform, not by Jim, but nothing in the repo says
  so, and Jim's rule is never AWS. Worth a one-line answer from Jim, then
  a line in the rotation table's "not ours to rotate" list.
- The App token the broker mints has `contents: write` on every branch.
  Only the ruleset stops a push to `main` (decision 0005 point 5).
  Conformance case 14 in forge's identities phase 4 issue covers it.
- `secrets/service/wrangler.toml` and the shared Worker tasks
  `cargo install worker-build` at deploy, which goes against "no Rust
  builds in CI". That's the deploy domain's call, not this one's.

## Already tracked

- Rotating the leaked `GITLAB_MONOREPO_TOKEN`:
  `forge/docs/issues/human/rotate-gitlab-monorepo-token.md`.
- The merger still uses `forge-gate-merge` instead of the `jimhillr-gate`
  service account (decision 0005 consequences):
  `forge/docs/issues/identities-phase-1-gitlab-names.md`.
- GitLab mints and session-end revoke for agents:
  `secrets/docs/issues/secrets-phase-2-agent-sessions.md`.
- `secrets.toml` and `chores secrets check`:
  `secrets/docs/issues/secrets-phase-0-secrets-toml.md`.
- The state passphrase never rotating: `infra/issues/iac-rotate-state-passphrase.md`.
- Renewing the sandbox token before 2026-12-28:
  `forge/docs/issues/human/dedicated-cloud-environment-and-secret-store.md`.
- The agent key from a network secret header, and `AGENT_KEY` naming:
  GitLab MR !72. `GITHUB_APP_ID` in git: MR !74. Secrets rules moving to
  `secrets/AGENTS.md`: MR !27.

## Not checked

- gitleaks itself: it isn't installed here and mise isn't either, so
  neither the history scan nor the git hooks ran. The pattern search above
  is a weaker stand-in.
- Live vendor settings (Cloudflare token scopes and expiry, GitHub
  environments and rulesets, GitLab protected variables). They need
  credentials this session shouldn't use.
- The deployed broker's behavior. It wasn't called, because a mint is a
  write to the budget and this run makes no writes.
- Deploy decision 0001's token move (stance rule 10). No deploy Worker
  exists yet to check.
