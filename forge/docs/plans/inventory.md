# Inventory: every process that depends on GitHub

- Status: Draft 2, 2026-11-28. Checked against the code.
- Issue: [forge-phase-0-inventory](../issues/forge-phase-0-inventory.md)
- Design: [decision 0001](../decisions/0001-provider-agnostic-processes.md)

## Source and how current it is

This was checked against a full clone bundle, `/mnt/project-files/forge/monorepo-full.bundle`. Main is at `7e169dd` (homer, #921, 2026-11-28 12:13 UTC). A peer thread made the bundle from its own clone, with no GitHub calls.

PRs merged after #921 and before the suspension at about 14:05 UTC aren't in it. Project memory says these touched processes:

- 930: the docs Attention tag;
- 935: the human-review label only;
- 954: the `chores quality` ratchet;
- 988: Lighthouse CI and `chores site-check`;
- 994: `chores repo-health`;
- 998: the cost-at-scale warning.

Rows that rely on those PRs say "after #921". Re-check them when GitHub is back, or when Jim's GitLab import exists.

## What we have, in numbers

- 28 workflows in `.github/workflows`.
- 3 repo-level config files, plus the PR template.
- 34 Dependabot entries.
- 4 GitHub environments.
- 2 rulesets.
- 25 secret names and 4 variables.
- 13 shell scripts and 6 Rust crates that call the GitHub API or read `GITHUB_*` variables.
- 17 Rust test files in `jimhillr/workflow_tests` that read the GitHub YAML directly.

## The main findings

1. **Most of the logic is already neutral.** Every CI job runs a `mise` task, a `standards/scripts/*.sh` script or a Rust CLI (`chores`, `evals`, `cost`, `threat`, `infra`). The YAML mostly does triggers, matrices, caching and secrets. So `chores forge render` is mostly about triggers, matrices and the `needs:` graph, not logic.
2. **The real lock-in is the GitHub API.** There are 13 scripts and 6 crates. The worst ones:
   - labels and statuses in `pull-request-ci.yml`, `pull-request-human-review.yml` and `infra-plan.yml`;
   - releases in `downloads.sh`;
   - branches and PRs in `resources.sh` and `all-retire-resources.yml`;
   - approvals in `auto-review.sh`;
   - environment checks in `infra/scripts/env-gate.sh`;
   - PR queues in pane's `queue.rs`.

   All of them need one `chores forge` client with an adapter per host. Phase 1 should add this as a new item (see the issue updates below).
3. **`GITHUB_STEP_SUMMARY` is used in 11 places.** GitLab and Forgejo have no step summary. A small `chores forge summary` (or a `ci-summary.sh` helper) should write to it when it's present, and otherwise to a job artifact, `summary.md`.
4. **The workflow tests are tied to GitHub.** `jimhillr/workflow_tests` (17 files, including `pinned_actions_tests.rs`) parses `.github/workflows/*.yml`. Once rendering exists, these tests should check the neutral definition and the drift check (case 11), not the generated YAML.
5. **Secrets are spread across 25 names.** `secrets.toml` must list all of them (section 3). On GitLab Free, the credential tier can't be protected the way GitHub environments protect it.

## Columns

- **Neutral home**: where the logic lives under decision 0001.
- **Host glue**: the per-host part. `chores forge render` generates it, or Jim sets it up per host.
- **Case**: the decision 0001 conformance case that proves it. A dash means no case covers it yet, and the gaps section lists those.
- **Phase**: the roadmap phase that moves it.

## 1. Workflows (28)

### 1.1 On pull requests (9)

| Workflow (name) | Jobs | Already runs | GitHub-only parts | Neutral home | Case | Phase |
| --- | --- | --- | --- | --- | --- | --- |
| `pull-request-ci.yml` (Pull Request CI) | ci (calls mise-projects), Secret scan, Dependency audit, Workflow audit, Security summary, Cost summary, Resource entries, **CI result** (the required check) | `mise run ci`, `//:audit`, `secrets-check.sh range`, `deps-check.sh`, `workflows-check.sh`, `threat summary`, `cost` CLI, `resources.sh` | `gh api` creates the labels `cost`, `security` and `needs-human` and sets or removes them. `origin/$BASE_REF` | `mise run //:pr-ci`, a new root task that wraps all eight jobs, plus `chores forge label` | 3, 6, 7 | 1 |
| `pull-request-summary.yml` (PR summary) | PR summary | `mise run //:pr-summary` (`pr-summary-check.sh`, `chores pr-body`, `chores badges`) | It reads the PR body from the event payload | The same task, with the MR body passed as `PR_BODY` by the rendered glue | – | 1 |
| `pull-request-human-review.yml` (Human review) | Human review label | `chores gate`, run from the **base** branch's chores so a PR can't change its own gate | Labels, reading reviews, and a cleanup of `statuses/$SHA` | Short term: `chores gate` plus `chores forge label`. Phase 2: the `jimhillr/gate` Worker. | 5 | 1, then 2 |
| `pull-request-agent-skills.yml` (Agent Skills) | validate-skills | `skills-ref==0.1.1` (pip) | none | `mise run //:skills` | 11 | 1 |
| `pull-request-review-decks.yml` (Review decks) | build | `review-decks.sh` | Uploads an artifact | `mise run //:review-decks` exists already. Artifacts per host. | – | 1 |
| `pull-request-closed-cleanup.yml` | delete-caches | inline `gh` | Actions caches API | `chores forge caches prune --pr N` | – | 1 |
| `infra-plan.yml` (Infra Plan) | stacks, plan (per stack), label | `infra/scripts/tofu.sh plan` | A GitHub App token (`GH_INFRA_READ_APP_*`). Labels the PR `credential-change`. **Read-only secrets in same-repo PR jobs** (open question from the threat check, rule 5). | `mise run //infra:plan`. Runs only on the primary, and never on MRs from forks or other hosts. | 10 | 3 |
| `evals-fire-drill.yml` | drill | `evals` CLI, `chores` | none | `mise run //evals:fire-drill` | – | 1 |
| `nightly-downloads.yml` | also runs on PRs (`paths:` filter) | see 1.3 | | | | |

### 1.2 On push to main (4), plus one chained run

| Workflow | What it does | GitHub-only parts | Neutral home | Case | Phase |
| --- | --- | --- | --- | --- | --- |
| `push-main.yml` (Push Main CI/CD) | Calls `mise-projects.yml` with deploy on, then `evals-store`. You can also run it by hand for one project and ref (rollback). | The `production` environment (deployment records). Cloudflare secrets. | `mise run //:affected --deploy`, then `mise run deploy`. Runs only on the **primary** host, and only for commits the gate wrote. | 10 | 3 |
| `infra-apply.yml` (Infra Apply) | On `infra/**`: plan in `infra`, then route, then apply in `infra`, then apply credentials in **`infra-credentials`** (Jim approves) | Environments with required reviewers, `env-gate.sh` (checks the environment through the API), GitHub App tokens | Primary only. The credential tier stays on GitHub until phase 4 (question 2). | 10 | 3 to 4 |
| `tofu-state-deploy.yml` (Deploy tofu_state) | Deploys the state Worker and smoke-tests it | The `infra` environment | `mise run deploy:worker` in `tofu_state`, primary only | 10 | 3 |
| `all-codeql.yml` | CodeQL on push, PR and weekly | CodeQL itself, and `security-events: write` | Semgrep job in `//:pr-ci`. CodeQL stays on where it's free, but nothing relies on it. | 6 | 1 |
| `pane-redeploy.yml` | `workflow_run` after Push Main, Nightly CI or Nightly CD finish, so pane's health page refreshes | `workflow_run` has no direct GitLab equivalent | A last job in the rendered main and nightly pipelines | – | 1 |

### 1.3 Scheduled (12)

Times are UTC, from the crons.

| Workflow | Cron | Runs | GitHub-only parts | Neutral home | Case | Phase |
| --- | --- | --- | --- | --- | --- | --- |
| `all-auto-review.yml` | every 15 min | `auto-review.sh` with `REVIEWER_TOKEN` (`reviewer` env) | Reviews API. jimhillr-reviewer never existed. | **Retire.** The gate Worker replaces it. | 4, 5 | 2 |
| `nightly-ci.yml` | 10:00 daily | mise-projects (all), evals-store | reusable workflow | `mise run ci` for every project | 3 | 1 |
| `nightly-cd.yml` | 10:30 daily | mise-projects deploy (all), evals-store | Cloudflare secrets | `mise run deploy`, primary only | 10 | 3 |
| `nightly-downloads.yml` | 10:30 daily, and on PR paths | `mise run //:downloads`, `release:<platform>`, `downloads.sh publish` | **GitHub Releases** (`gh release create/edit/upload`), Android keystore secrets | Binaries to R2 or Cloudflare (question 4). GitHub Releases becomes one mirror. | – | 3 |
| `nightly-coverage.yml` | 11:30 daily | `coverage.sh run/store` | Results branch `coverage-results`, `GITHUB_RUN_ID/SHA` | `coverage.sh`. The results branch is written by the gate, since CI never pushes. | – | 1 |
| `all-dependency-audit.yml` | 10:30 daily | `deps-check.sh --all`, `workflows-check.sh --all` | none | Same, plus osv-scanner | 7 | 1 |
| `evals-triage.yml` | 12:30 daily | `evals.sh triage` | Force-pushes branch `evals-triage` for PR triage to open | `evals triage` writes an artifact, and the gate opens the MR | – | 1 |
| `infra-drift.yml` | 15:30 Mondays | `tofu.sh drift` per stack | App token | primary only | 10 | 3 |
| `all-free-tier-usage.yml` | 15:00 Mondays | usage (`free-tiers.sh`), Billing check (`infra` env), Secret scan full history, **GitHub security settings**, Live threat check | `free-tiers.sh` reads GitHub artifact and cache usage. `billing-check.sh` reads GitHub billing. The security-settings job checks private vulnerability reporting through the API. | Same scripts, with each host's usage behind `chores forge usage`. The settings check becomes part of conformance. | 6, 10 | 1 |
| `all-retire-resources.yml` | 16:00 Mondays | `chores retire-temporary`, `resources.sh sweep`, calls `all-delete-branches` | Lists branches and PRs with `gh api` | `chores forge branches/prs` | – | 1 |
| `telemetry-feedback-export.yml` | 14:00 Tuesdays | `feedback.sh query/store` | none beyond `GITHUB_RUN_ID` | as is | – | 1 |
| `infra-mint.yml` | 14:17 on the 1st of Jan, Apr, Jul, Oct | `mint.sh run` in **`infra-credentials`** and triggers `tofu-state-deploy` with `gh workflow run` | Writes the secrets into GitHub through the infra App | Mints per host. Stays Jim-gated, and stays GitHub-only until phase 4. | 10 | 4 |

### 1.4 Reusable or manual only (3)

| Workflow | Used by | Neutral home | Phase |
| --- | --- | --- | --- |
| `mise-projects.yml` | push-main, nightly-ci, nightly-cd, pane-redeploy, pull-request-ci. It does the plan and a matrix of `mise run ci`, `//:audit`, `evals`, `deploy`. | It becomes the template that `chores forge render` expands: one job per project from `//:affected`. GitLab gets `parallel:matrix` or a generated child pipeline. | 1 |
| `evals-store.yml` | push-main, nightly-ci, nightly-cd | `evals.sh store` | 1 |
| `all-delete-branches.yml` | all-retire-resources, by hand (dry run by default) | `chores forge branches delete`, run by the gate's token | 2 |

The `workflows/README.md` and `TROUBLESHOOTING.md` docs move to `standards/docs/ci.md`, and they describe the neutral definition.

## 2. Rulesets and branch protection

| Rule | Today | Neutral design | Case |
| --- | --- | --- | --- |
| **Default** ruleset, set by hand | Main needs a PR, 1 approval, no force push, no deletion, and `require_extra_approval_for_unattributed_changes` (the IaC provider can't set this) | Each host protects main, with Jim as the only merger. Required: "CI result" and, from phase 2, `jimhillr/gate`. Approval rules move into the gate. | 1, 2, 4 |
| **CI** ruleset (`infra/src/stacks/github.rs`, `github_repository_ruleset`, not applied) | Requires `CI result` | `chores forge render --settings` writes the per-host protection. Conformance checks it. | 3 |
| Squash auto-merge | Agents and triage turn it on | The gate's merge trains | 4 |
| Labels: `needs-human`, `human-review`, `credential-change`, `security`, `cost` | Created on the fly by workflows. They drive triage. | Labels are display only. The gate decides from `reviewers.toml` and the changed paths. | 5 |

## 3. Environments and secrets

Workflows use 4 GitHub environments: `production`, `infra`, `infra-credentials` and `reviewer`. `infra-mint.yml` runs in `infra-credentials`. No `infra-mint` environment is used, although memory said Jim would create one. Only `infra-credentials` appears in `infra/src/stacks/github.rs`.

The table lists the secrets read by the jobs that run in each environment. A name can be read in more than one place.

| Environment | Secrets its jobs read | Neutral design |
| --- | --- | --- |
| `production` | none (deployment records only) | Pane reads deploy results from CI output |
| `infra` | Only here: `CLOUDFLARE_INFRA_APPLY_TOKEN`, `AUTH0_INFRA_APPLY_*`, `CLOUDFLARE_BILLING_READ_TOKEN`, `GITHUB_BILLING_READ_TOKEN`, `POSTHOG_BILLING_READ_KEY`. Shared with other jobs: the read tokens, `TOFU_STATE_*` | Protected variables on the primary host only |
| `infra-credentials` | Only here: `CLOUDFLARE_INFRA_CREDENTIALS_TOKEN`, `AUTH0_INFRA_CREDENTIALS_*`, `GH_INFRA_CREDENTIALS_APP_KEY` (with the `_ID` variable). Also `CLOUDFLARE_API_TOKEN`, `TOFU_STATE_PASSPHRASE`, `TOFU_STATE_WRITE_PASSWORD` | Jim-gated. GitLab Free has no protected environments, so it stays on GitHub (question 2). |
| `reviewer` | `REVIEWER_TOKEN` | Retire |
| No environment (repo-level, readable by PR jobs from same-repo branches) | `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`, `CLOUDFLARE_INFRA_READ_TOKEN`, `AUTH0_INFRA_READ_*`, `GH_INFRA_READ_APP_KEY` (+ `_ID` var), `TOFU_STATE_PASSPHRASE`, `TOFU_STATE_READ_PASSWORD`, `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`. Vars `TOFU_STATE_ORIGIN`, `POSTHOG_API_HOST`. | Named in `secrets.toml` with scope (pr, main, credential), never the value. Case 10 checks they exist and are hidden from MR pipelines. |

That's 25 secret names (`GITHUB_TOKEN` not counted) and 4 variables: `TOFU_STATE_ORIGIN`, `POSTHOG_API_HOST`, `GH_INFRA_READ_APP_ID` and `GH_INFRA_CREDENTIALS_APP_ID`. `infra-plan.yml` and `infra-drift.yml` read the infra read tokens with no environment. On GitLab, those must be protected variables, so MR pipelines can't see them (case 10).

## 4. Repo-level config and native features

| Item | Used for | Neutral design | Case |
| --- | --- | --- | --- |
| `.github/dependabot.yml`: 34 entries (25 cargo, 7 npm, 1 pip, 1 github-actions) | Bump PRs. `deps-check.sh` fails when a lockfile has no entry. | Renovate, one `renovate.json`, run as a scheduled CI job on any host. `deps-check.sh` checks Renovate coverage instead. | 7 |
| Dependabot alerts and security updates (`github_repository_vulnerability_alerts`, `_dependabot_security_updates` in IaC) | The repo-health Security light | osv-scanner in CI, with results in the repo-health file | 7 |
| CodeQL (`all-codeql.yml`) | Code scanning | Semgrep job | 6 |
| Secret scanning and push protection | Blocks pushed secrets | gitleaks already runs in lefthook, PR CI and the weekly history scan (`.gitleaks.toml`, `.gitleaksignore`) | 6 |
| Private vulnerability reporting | `SECURITY.md`. The weekly job fails if it's off. | Question 3 | – |
| `.github/zizmor.yml` | zizmor ignores (SEC-005) | Lints only the GitHub and Forgejo output. GitLab output gets `glab ci lint` or the CI lint API. | 11 |
| `.github/WORKFLOW_CONVENTIONS.md` | A pointer to `standards/docs/workflow-conventions.md` | The conventions apply to the neutral definition | – |
| `.github/pull_request_template.md` | The six PR sections (Attention ... Details) | Host-neutral already. Render a copy as `.gitlab/merge_request_templates/Default.md` and `.forgejo/pull_request_template.md`. | – |
| CODEOWNERS | **None exists** (checked). Decision 0019 chose `reviewers.toml`. | No change | 5 |
| GitHub Releases | Nightly game downloads | Question 4 | – |
| Actions caches (`Swatinem/rust-cache` in 10 workflows) and artifacts | Speed, and passing plans between jobs | Per-host cache config in the rendered YAML. GitLab `cache:` and `artifacts:`. | – |
| `workflow_run`, reusable `workflow_call`, `workflow_dispatch` inputs | Chaining and rollback | Rendered as `needs:`, child pipelines and GitLab pipeline variables | 11 |
| GitHub Apps: Claude (agents), infra credentials App, infra read App, and the proposed `jimhillr-automation` | Tokens | One machine identity per host. GitLab uses project or group access tokens. | – |
| Pinned actions (`pinned_actions_tests.rs`) | Supply chain | GitLab: pin images by digest. Forgejo: same pins as GitHub. | 11 |

## 5. Code that calls the host

| File | Host calls | Change |
| --- | --- | --- |
| `standards/scripts/auto-review.sh` | reviews, PRs | Retire, replaced by the gate |
| `standards/scripts/resources.sh` | branches, PRs (paginated) | `chores forge` |
| `standards/scripts/downloads.sh` | releases, plus `gh api -X PATCH` | `chores forge release`, or R2 |
| `standards/scripts/evals.sh` | `gh api`, run URLs | `chores forge` and neutral run URLs |
| `standards/scripts/free-tiers.sh`, `billing-check.sh` | GitHub usage and billing | Per-host usage adapters |
| `standards/scripts/coverage.sh`, `feedback.sh`, `threat-live.sh`, `pr-summary-check.sh` | `GITHUB_STEP_SUMMARY`, `GITHUB_RUN_ID`, `GITHUB_SHA` | A tiny neutral env layer: `CI_SHA`, `CI_RUN_URL`, `CI_SUMMARY` |
| `infra/scripts/env-gate.sh`, `mint.sh`, `tofu.sh` | environments API, `GITHUB_TOKEN` | Credential tier stays on GitHub. The rest uses the neutral env layer. |
| `infra/src/stacks/github.rs` | GitHub provider: repo, rulesets, environments, alerts | Add a `gitlab` stack later (provider `gitlabhq/gitlab`). Branch protection on GitLab stays Jim-only. |
| `pane/model/src/queue.rs`, `acks.rs` | api.github.com PRs and search | Read the gate's API |
| `evals/cli`, `cost/cli`, `risk/model/rules.rs`, `controlled_chaos/src/telemetry.rs` | `GITHUB_SHA`, `GITHUB_SERVER_URL`, `GITHUB_TOKEN` | Neutral env layer |
| `.agents/skills/open-pull-request`, `standards/docs/scheduled-tasks/pr-triage.md` | `gh pr create`, labels, merges | `chores forge pr open` (about 4 writes), with budgets enforced. Triage reads the gate queue. |
| `jimhillr/workflow_tests` (17 test files) | Parse the GitHub YAML | Test the neutral definition, plus the drift check |

## 6. Already neutral

These need no change beyond the env layer above.

- **lefthook** (`lefthook.yml`): pre-commit and pre-push run `standards/scripts/hooks.sh`.
- **Root `mise` tasks** (8): `//:affected`, `//:projects`, `//:audit`, `//:issues`, `//:review-decks`, `//:hooks`, `//:downloads`, `//:pr-summary`.
- **Task templates** (`standards/tasks/*.toml`, 8 types: rust, bevy-game, cloudflare-pages, cloudflare-worker, cloudflare-worker-assets, dioxus-web, perseus-web, docs). They give `fmt-check`, `lint`, `build`, `test`, `ci:deps`, `ci`, `fix`, `dev`, `release`, `deploy`, `evals`.
- **`chores` commands** (13 at #921): `next-task`, `pr-body`, `badges`, `gate`, `retire-temporary`, `user-docs`, `sweep`, `conflict-markers`, `evals-check`, `threat-check`, `shell-scripts`, `new-issue`, `new-human-task`. After #921, memory adds `quality` (954), `site-check` (988) and `repo-health` (994).
- **Other CLIs:** `evals`, `cost`, `threat`, `infra`.
- **Issues, plans and decisions** are files (decision 0006), so they're already neutral.

## Gaps in the conformance suite

These processes have no case in decision 0001. I've sent this list to the conformance thread.

1. The PR body check (PR-001) runs and blocks on every host.
2. Renovate opens a bump MR on every host.
3. Scheduled pipelines fire on every host: nightly CI and the weekly scans.
4. Cleanup removes caches and bot branches after an MR closes.
5. Game downloads stay reachable when the primary host is down.
6. Per-host settings match: auto-delete branches, squash only, and vulnerability reporting.
7. A step summary or job report appears on every host.

## GitLab Free parity, checked against the code

| What we use | GitLab Free | Plan |
| --- | --- | --- |
| Required approvals (Default ruleset) | No | `jimhillr/gate` status |
| Environments with required reviewers (`infra-credentials`) | No | Stays on GitHub until the OIDC token exchange |
| Push protection | No push rules | gitleaks in hooks and CI (exists) |
| Dependency scanning and alerts | No | osv-scanner and Renovate |
| CodeQL | SAST is free (Semgrep-based) | Our own Semgrep job, so every host is the same |
| `workflow_run` chaining | No | `needs:` in one pipeline |
| Releases API | Yes, free | Works, but R2 is preferred (question 4) |
| Matrix jobs | `parallel:matrix` or child pipelines | Render |
| Step summary | No | Neutral `CI_SUMMARY` artifact |

## Jim's answers (2026-11-28)

1. **GitLab import:** none for now. Re-check the PRs merged after #921 when GitHub returns.
2. **Credential jobs:** yes. `infra-mint` and the credential tier of `infra-apply` stay GitHub-only, behind Jim's `infra-credentials` approval, until the phase 4 secret secret management.
3. **Vulnerability reporting:** Jim asked for a proposal and a tech selection, then accepted [decision 0003](../decisions/0003-vulnerability-reporting.md). It lands in the risk domain ([issue](../issues/forge-phase-1-risk-domain.md)) and uses `security@jimhillr.com` through Cloudflare Email Routing, `security.txt` on every site, and GitHub PVR kept on.
4. **Game downloads:** yes. They move from GitHub Releases to R2, with GitHub Releases kept as a mirror. This goes ahead together with the R2 backups approval in decision 0002.
