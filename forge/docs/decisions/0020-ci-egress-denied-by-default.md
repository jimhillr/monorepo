# forge decision 0020: CI runners deny network egress by default

- Status: Proposed (needs Jim's approval).
- Date: 2026-12-21
- Deciders: Jim
- Asked by: Jim, 2026-12-21 19:54 UTC: "Ideally we restrict external
  egress to posthog from our runners." Then 19:55 UTC: "In fact we should
  block all egress from our runners unless explicitly allowed. Deny by
  default."
- Related: [risk side-effect guards plan](../../../risk/docs/plans/2026-12-side-effect-guards.md)
  (layer 4 does the same for Workers; its tool table put StepSecurity
  harden-runner on **Hold** because it is a GitHub-only dependency),
  forge [0001](0001-provider-agnostic-processes.md) (provider agnostic),
  [0006](0006-prebuilt-ci-tools.md) (prebuilt, sha-pinned CI tools),
  [0009](0009-private-github.md) (runner seats, own runner),
  [0012](0012-gitlab-ci-in-the-repo.md) (GitLab checks run from main),
  [standards decision 0053](../../../standards/docs/decisions/0053-e2e-ui-testing.md)
  and its [research](../../../standards/docs/research/2026-12-e2e-ui-testing.md)
  (Skyvern's rustwright posts an `engine_launched` event to PostHog on
  every launch unless `DO_NOT_TRACK` or `DISABLE_TELEMETRY` is set).

## Context

Every CI job today can reach any host on the internet. A compromised
crate, npm package, action or tool can send source, tokens or build
outputs anywhere, and some of our tools phone home on their own
(rustwright to PostHog, wrangler to Cloudflare's metrics endpoint). We
only find out when a sandbox proxy happens to refuse the call, as it did
in the rustwright trial.

We run CI in three places:

| Where | Runner | Who controls the network | Can a job firewall itself? |
| --- | --- | --- | --- |
| GitHub Actions, 28 workflows | GitHub-hosted `ubuntu-24.04` / `ubuntu-latest` VMs, one `macos-15` matrix leg | GitHub | Yes: the job has passwordless `sudo`, so it can load nftables rules, then give `sudo` up |
| GitLab CI, `forge/ci/gitlab/checks.yml` | GitLab.com hosted Linux runners: a fresh VM per job, the job in a Docker container. `saas-linux-*` runners run [privileged](https://docs.gitlab.com/ci/runners/hosted_runners/linux/) | GitLab | Yes, inside the job container (privileged, so it holds `NET_ADMIN`) |
| Our own seat (later) | Cloudflare Containers or a Flux box ([private GitHub phase 4](../../issues/private-github-phase-4-own-runner.md)) | Us | Not needed: the host enforces it, outside the job |

What every job reaches today, from reading the configs (phase 1 measures
it for real; anything not listed here shows up there):

| Need | Hosts | Jobs |
| --- | --- | --- |
| Forge control plane (runner, logs, artifacts, caches, action downloads) | `github.com`, `api.github.com`, `*.actions.githubusercontent.com`, `codeload.github.com`, `pkg.actions.githubusercontent.com`, artifact and cache blob storage (inferred `*.blob.core.windows.net`, confirm in phase 1); GitLab: `gitlab.com` | All |
| Release downloads (mise `github:` tools, osv-scanner, gitleaks, prebuilt tools, OpenTofu providers) | `github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com` | PR CI, security scans, infra, licenses |
| OS packages | `archive.ubuntu.com`, `security.ubuntu.com`, `azure.archive.ubuntu.com` | GitLab jobs, review decks, Playwright deps |
| Rust | `sh.rustup.rs`, `static.rust-lang.org`, `index.crates.io`, `static.crates.io` | All Rust builds |
| Node | `registry.npmjs.org`, `nodejs.org` | Web projects, review decks, wrangler |
| mise | `mise.run`, `mise-versions.jdx.dev` | All `mise run` jobs |
| Browsers | `cdn.playwright.dev`, `playwright.download.prss.microsoft.com` | Web e2e, review decks |
| Vulnerability data | `api.osv.dev`, `osv-vulnerabilities.storage.googleapis.com` | Dependency audit, security scans |
| Infra | `registry.opentofu.org`, `api.cloudflare.com` | infra plan, apply, drift, mint; tofu state deploy |
| Deploys and smoke checks | `api.cloudflare.com`, `*.jimhillr.com`, `*.jim-hill-r.workers.dev`, `*.pages.dev` | push-main, weekly CD, public surfaces, pane redeploy, Bear Down gameday |
| Our broker | `jimhillr-secrets.jim-hill-r.workers.dev`, `secrets.jimhillr.com` | Jobs that mint tokens |
| Provenance | Sigstore (`fulcio.sigstore.dev`, `rekor.sigstore.dev`, `tuf-repo-cdn.sigstore.dev`) | tools-chores, licenses, free-tier usage |
| Vendor billing reads | `us.posthog.com`, `api.github.com`, `api.cloudflare.com` | `all-free-tier-usage.yml` only |
| Product data | `api.balldontlie.io` and the data sources Bear Down's refresh reads | Bear Down data deploys |

No job needs PostHog's ingestion hosts. The one PostHog call a runner
makes on purpose is the billing read in `all-free-tier-usage.yml`, which
is already moving to the job engine
([jobs-free-tier-usage](../../../operate/issues/jobs-free-tier-usage.md)).

## Decision

1. **Deny by default.** A CI job reaches only hosts on its allowlist.
   Everything else is refused at connect time, and the refusal is
   reported (host, job, never the URL path or body).
2. **One allowlist file, in the repo, vendor neutral:**
   [`forge/ci/egress.toml`](../../ci/egress.toml). A `base` set every job
   gets (forge control plane, package registries, toolchains), named
   extra sets a job opts into (`deploy`, `infra`, `browsers`, ...), and a
   `never` list no job may allow. Adding a host is a reviewed PR that
   says why; the file is on the `minting` review path once enforcement is
   live, like `.gitlab-ci.yml`.
3. **PostHog is on the `never` list.** `*.posthog.com` and
   `*.i.posthog.com` are blocked on every runner. The billing read keeps
   a one-job exception (`us.posthog.com`, `all-free-tier-usage.yml`
   only) until the job engine takes it over, then the exception is
   deleted.
4. **Telemetry off in every job, now.** Every workflow and the GitLab
   checks set `DO_NOT_TRACK=1`, `DISABLE_TELEMETRY=1` and
   `WRANGLER_SEND_METRICS=false`. This lands with this decision. The
   allowlist still blocks a tool that ignores them.
5. **Our own enforcer, in Rust: `forge/egress`.** A small prebuilt,
   sha-pinned binary (decision 0006) that a job runs as its first step:
   - a DNS resolver on loopback that answers only allowlisted names and
     adds each answer to an nftables set;
   - nftables rules: drop all output except loopback, the resolver's
     upstream, and addresses in the set; log drops;
   - `audit` mode (log, don't drop) and `enforce` mode;
   - on GitHub, after loading the rules it removes the runner user's
     `sudo` and `docker` rights, so later steps can't undo them;
   - a summary of allowed and refused hosts in the job summary.
   No harden-runner or other GitHub-only action: the same binary runs on
   GitHub, GitLab and our own seat.
6. **Honest limits.** On forge-hosted runners the guard runs inside the
   job, so it stops tools and dependencies that phone home but not a job
   step that already has root before the guard runs. On GitLab the job
   stays root inside its container. The real guarantee comes with our own
   runner seat, where the host applies the same allowlist outside the
   job.
7. **A check keeps it true.** `chores` fails a PR when a workflow or a
   GitLab job lacks the guard as its first step, lacks the telemetry
   variables, or allows a host on the `never` list.

## Rollout

| Phase | What | Done when |
| --- | --- | --- |
| 0 (this PR) | This decision, `forge/ci/egress.toml`, the AGENTS.md rule, telemetry variables in every workflow and GitLab job | Lands |
| 1 | Build `forge/egress`; run it in `audit` mode on every GitHub workflow and GitLab job for a week; fill `egress.toml` from what jobs really reach | A week of reports; every reached host is listed or removed |
| 2 | `enforce` on GitHub Linux jobs, drop `sudo` and `docker` after | All GitHub Linux jobs green under enforce for a week |
| 3 | `enforce` in GitLab job containers, including the generated per-project jobs | Same, on GitLab |
| 4 | The `chores` check (point 7) | A PR that drops the guard fails |
| 5 | macOS leg: `pf` rules from the same file, or drop the leg | macOS jobs enforced or gone |
| 6 | Our own runner seat enforces at the host | Seat on with host-level allowlist |

To-dos: `forge/issues/ci-egress-*.md`.

## Alternatives

- **StepSecurity harden-runner.** Does this on GitHub only, and it is a
  third-party action with its own SaaS; it fails "GitHub is only a forge"
  and does nothing on GitLab. Rejected (the side-effect guards plan
  already put it on Hold).
- **An allowlisting HTTPS proxy via `HTTPS_PROXY`.** Tools that ignore
  the variable (or speak raw TCP, DNS or QUIC) bypass it. Kept only as an
  idea for the own-runner seat, behind the host firewall.
- **Block only PostHog.** What Jim asked first; he then asked for deny by
  default, which also covers the next unknown phone-home.

## Cost at scale

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 (public repo: GitHub-hosted minutes are free) | GitLab Free's 400 CI minutes: the guard adds about 5 s per job, about 1% of a typical job | About 6 PRs over the phases |
| 5x projects | $0 | About 5x the GitLab seconds; still about 1% per job | Allowlist reviews grow with new tools, a few a month |
| 100x projects | $0 on forge runners while the repo stays public; our own seat by then (decision 0009) | GitLab minutes run out long before the guard matters; own seat | Allowlist edits weekly; the audit report keeps them cheap |

## Consequences

- A new tool that downloads from a new host fails CI until its host is
  added, by PR, with a reason. That is the point, and the job summary
  says which host was refused.
- Tools stop sending telemetry from CI today, even before enforcement.
- Jobs that deploy or call vendors carry their extra sets by name, so a
  reviewer can see what a job may reach from its config.
