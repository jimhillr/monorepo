# forge decision 0008: `jimhillr-reviewer` runner under private-GitHub costs

- Status: Accepted (Jim, 2026-12-02)
- Date: 2026-12-02
- Deciders: Jim
- Asked by: Jim, 2026-12-02 (long-term vision to return `jimhillr/monorepo` on GitHub to a private repository, and choosing where the `jimhillr-reviewer[bot]` runner should live)
- Number: project-local, like the other forge decisions
- Related: [forge decision 0001](0001-provider-agnostic-processes.md),
  [forge decision 0005](0005-machine-identities.md),
  [forge decision 0007](0007-gate-pushes-to-both-forges.md),
  [forge roadmap](../roadmap.md),
  [github-apps.md](../runbooks/github-apps.md),
  [machine identities plan](../plans/2026-11-machine-identities.md),
  [decision 0010](../../../standards/docs/decisions/0010-credential-second-approval.md),
  [decision 0014](../../../standards/docs/decisions/0014-faster-pr-approvals.md),
  [decision 0019](../../../standards/docs/decisions/0019-review-roles.md),
  [reviewers.toml](../../../standards/reviewers.toml),
  [limits.toml](../../../standards/radar/limits.toml),
  [jimhillr-reviewer-account.md](../../../standards/docs/runbooks/jimhillr-reviewer-account.md) (superseded Gen-1 runbook)

## Context

1. **Private-GitHub long-term goal.** Jim wants `jimhillr/monorepo` on GitHub
   to return to a **private** repository once the forge and CI architecture
   support it ([roadmap](../roadmap.md#long-term-return-github-to-a-private-repository)).
   On a public repo, GitHub Actions standard Linux runners are unlimited; on a
   private repo on GitHub Free, all workflows share **2,000 Linux minutes a
   month** ($12 of compute) and **500 MB** of artifact storage
   ([limits.toml](../../../standards/radar/limits.toml)).
2. **Legacy Gen-1 auto-review.** [Decision 0014](../../../standards/docs/decisions/0014-faster-pr-approvals.md)
   introduced a third GitHub **user** account (`jimhillr-reviewer`,
   formerly tracked in `issues/human/jimhillr-reviewer-account.md`, with its
   superseded runbook preserved at
   [jimhillr-reviewer-account.md](../../../standards/docs/runbooks/jimhillr-reviewer-account.md))
   driving [`.github/workflows/all-auto-review.yml`](../../../.github/workflows/all-auto-review.yml)
   and [`standards/scripts/auto-review.sh`](../../../standards/scripts/auto-review.sh)
   on a 15-minute GitHub Actions cron (`*/15 * * * *`). That workflow was never
   activated because `REVIEWER_TOKEN` was never created, and
   [forge decision 0005](0005-machine-identities.md) replaced machine user
   accounts with three GitHub Apps: `jimhillr-agt`, `jimhillr-gate`, and
   **App 3: `jimhillr-reviewer`** (`jimhillr-reviewer[bot]`).
3. **Scope already chosen by Jim (2026-12-02).** `jimhillr-reviewer[bot]` is
   authorized to approve only:
   - **Product-plane `change` PRs** that are out of draft, based on `main`,
     have all checks green, carry no red or orange label or attention tag, stay
     within size limits, and touch no other review domain (`requirements`,
     `cost`, `risk`, `quality`, `credential`, `minting`, or `docs`-only).
   - **Green patch and minor Dependabot bumps** across the **product**,
     **shared**, and **dev** planes, **excluding**:
     - `credential` and `minting` paths (`infra/`, `tofu_state/`,
       `**/secrets.toml`, `standards/reviewers.toml`,
       `.github/workflows/infra-mint.yml`),
     - major bumps (including `0.x` minor bumps, per
       [Safe-to-approve rules](../../../standards/docs/pull-requests.md#safe-to-approve-rules)),
       and
     - pinned dependencies listed in [AGENTS.md](../../../AGENTS.md#project-rules-and-notes)
       (`dioxus` in `cahokia`, `sycamore` in `sparkhill/website` and
       `profiles/jimhillr`, `terrars` in `infra`).
   - Everything else waits for Jim, and Jim still reviews every merged PR
     afterward on pane's Acknowledge page.
4. **Architectural question.** Where should the `jimhillr-reviewer[bot]`
   runner live so it fits the private-GitHub cost model, our Cloudflare free
   budgets, and our multi-forge architecture?

## Decision

Accepted by Jim on 2026-12-02:

1. **Option A — Cloudflare Worker (`forge/reviewer`) on Workers Free,
   webhook-driven with a fallback sweep on `forge/merger`'s existing cron
   (0 new Cron Triggers).** `forge/reviewer` handles `pull_request`,
   `check_suite`, and `status` webhooks directly and relies on `forge/merger`'s
   existing cron for periodic fallback sweeps, keeping the repo at 3 of 3
   budgeted Cron Triggers (5 free), `$0/mo` at Now and 5x (`$0–$5/mo` at 100x),
   and `0` GitHub Actions minutes/month even when GitHub returns to private.
   One Rust Worker serves GitHub, GitLab, and Forgejo.
2. **Agreed approval scope.** `jimhillr-reviewer[bot]` approves only
   product-plane `change` PRs (out of draft, based on `main`, all checks green,
   no red/orange label or attention tag, within size limits, touching no other
   review domain) and green patch/minor Dependabot bumps across the `product`,
   `shared`, and `dev` planes — excluding `credential`/`minting` paths
   (`infra/`, `tofu_state/`, `**/secrets.toml`, `standards/reviewers.toml`,
   `.github/workflows/infra-mint.yml`), major bumps (including `0.x` minor
   bumps), and pinned dependencies in
   [AGENTS.md](../../../AGENTS.md#project-rules-and-notes).
3. **Supersede the Gen-1 user account.** GitHub App 3 (`jimhillr-reviewer`,
   [github-apps.md](../runbooks/github-apps.md#app-3-jimhillr-reviewer))
   supersedes the legacy Gen-1 user-account human task
   (`issues/human/jimhillr-reviewer-account.md`, deleted in this PR). The
   legacy runbook at
   [standards/docs/runbooks/jimhillr-reviewer-account.md](../../../standards/docs/runbooks/jimhillr-reviewer-account.md)
   is retained and marked superseded.

## Options

### Option A (Accepted): Cloudflare Worker (`forge/reviewer`, or route inside `forge`) on Workers Free

A Rust Cloudflare Worker holding App 3's `GITHUB_APP_KEY` secret (and later
GitLab / Forgejo reviewer tokens, until `secrets/service` Secrets Store takes
over). It evaluates open PRs against the shared Rust rules (reusing
[`forge/ci/gate`](../../ci/README.md) plane/domain logic and
[`standards/reviewers.toml`](../../../standards/reviewers.toml)) and posts an
`APPROVE` review as `jimhillr-reviewer[bot]` when every rule passes.

- **Money cost:** **$0/mo** on both public and private GitHub (Now and 5x);
  $0–$5/mo at 100x if account-wide Workers requests cross 100,000/day.
- **GitHub Actions minutes:** **0 minutes/month**, whether GitHub is public or
  private.
- **Cloudflare free-tier headroom** (checked against
  [limits.toml](../../../standards/radar/limits.toml)):
  - **Workers:** 6 Workers currently exist in the repo (`pane`, `tofu_state`,
    [`forge/merger`](../../merger/wrangler.toml),
    [`forge/gate`](../../gate/wrangler.toml) [phase 0 local-only],
    `telemetry`, `secrets/service`) vs **25 budgeted** and **100 free**.
    Adding `forge/reviewer` uses 7 of 25 (28%).
  - **Cron Triggers:** **3 triggers** are currently declared across the repo
    (2 in [`forge/merger/wrangler.toml`](../../merger/wrangler.toml):
    `*/2 * * * *` and `* * * * *`; 1 in
    [`forge/gate/wrangler.toml`](../../gate/wrangler.toml): `*/5 * * * *`) vs
    **3 budgeted** and **5 free**. To stay inside the 3-trigger budget with
    **0 new Cron Triggers**, `forge/reviewer` should run **webhook-driven**
    (`pull_request`, `check_suite`, `status` events — the same pattern as App
    2 in [github-apps.md](../runbooks/github-apps.md#app-2-jimhillr-gate))
    with an optional fallback sweep piggybacking on `forge/merger`'s existing
    coordinator cron (or reusing `forge/merger`'s retiring `*/2` backstop cron
    once `COORD_PUSH="1"` no longer needs it). Alternatively, Jim can raise
    the `cron_triggers` budget from 3 to 4 (still within Cloudflare's 5 free).
  - **Requests and CPU:** ~150–500 Worker requests/day Now and ~1,000–3,000/day
    at 5x vs **100,000/day free**; evaluation is pure JSON/TOML rule checking
    under 2 ms CPU vs **10 ms/request free**.
- **Multi-forge:** Native support for GitHub, GitLab, and Forgejo from one
  Rust service ([decision 0001](0001-provider-agnostic-processes.md)).
- **Key storage:** App 3 private key lives only as a Cloudflare Worker secret,
  matching [github-apps.md](../runbooks/github-apps.md#where-secrets-go)
  ("Never in git, a GitHub secret, OpenTofu state...").
- **Claude Code build effort:** ~1–2 thread-days (reuses GitHub App JWT
  signing from `forge/merger` and plane/domain parsing from `forge/ci/gate`).

### Option B: GitHub Actions workflow (`All Auto Review`, Rust `chores` command + App 3 token)

Replace [`standards/scripts/auto-review.sh`](../../../standards/scripts/auto-review.sh)
with a Rust `chores` subcommand invoked by
[`.github/workflows/all-auto-review.yml`](../../../.github/workflows/all-auto-review.yml),
minting a short-lived App 3 installation token from a GitHub environment
secret.

- **Money cost on public GitHub:** $0/mo (unlimited Actions minutes).
- **Money cost on private GitHub:** GitHub Free gives **2,000 Linux
  minutes/month** shared across every workflow in the repo.
  - Current 15-minute schedule (`*/15 * * * *`) at ~1 min/run = **~2,880
    min/mo (144% of the entire private repo quota)** — stalls CI every month
    before a single PR build runs, or costs ~$7/mo+ overage ($0.008/min) on
    top of build CI.
  - Slowed to every 30 minutes at ~1 min/run = **~1,440 min/mo (72% of the
    entire private quota)** left almost nothing for build/test CI.
  - At 5x or 100x project scale (event-driven or frequent polling), easily
    exhausts 2,000 min/mo and stalls CI (free-tier rule: stop rather than pay)
    or bills $10–$100+/mo.
- **Multi-forge:** GitHub-only; covering GitLab would consume GitLab Free's
  400 compute minutes/month, and Forgejo would need a separate runner.
- **Key storage:** Puts App 3's private key in a GitHub `reviewer` environment
  secret, conflicting with
  [github-apps.md](../runbooks/github-apps.md#where-secrets-go).
- **Claude Code build effort:** ~0.5–1 thread-day.

### Option C: Hybrid — event-driven GitHub Actions now, migrate to `forge/reviewer` Worker before flipping GitHub private

Run a Rust `chores` reviewer in GitHub Actions triggered only on
`pull_request` (ready/synchronize/labeled) and `check_suite` (completed) — no
cron — while GitHub is public, then build and cut over to the Option A Worker
before making GitHub private.

- **Money cost:** $0/mo while GitHub stays public. On private GitHub before
  migration: ~10–20 PRs/day × ~2 runs × ~1 min = **~600–1,200 min/mo (30–60%
  of the 2,000 min/mo private quota)** at Now, and **~3,000–6,000 min/mo** at
  5x (exhausts free quota).
- **Multi-forge:** GitHub-only until migrated to the Worker.
- **Key storage:** Requires Jim to put App 3's private key in a GitHub secret
  now, then rotate/move it to Cloudflare Workers later (two human credential
  steps instead of one).
- **Claude Code build effort:** ~0.5–1 thread-day now + ~1–2 thread-days for
  the Worker later = **~1.5–3 thread-days total** (spends extra Claude budget
  on throwaway workflow glue).

### Side-by-side comparison

| Criterion | Option A: Cloudflare Worker (Accepted) | Option B: GitHub Actions (cron) | Option C: Event-driven Actions, then Worker |
| --- | --- | --- | --- |
| Public GitHub money | $0/mo | $0/mo | $0/mo |
| Private GitHub money (Now) | **$0/mo** (0 Actions min) | Stalls CI or ~$7–$15/mo overage (1,440–2,880 min/mo) | $0/mo if migrated first; 600–1,200 min/mo (30–60% quota) if not |
| Private GitHub Actions min/mo | **0** | 1,440–2,880 (cron alone) | 600–1,200 (Now), 3,000+ (5x) until migrated |
| Multi-forge (GitHub + GitLab + Forgejo) | Yes, one Worker | GitHub-only | GitHub-only until migrated |
| App 3 key location | Worker secret (matches runbook) | GitHub secret (conflicts with runbook) | GitHub secret now, moved to Worker later |
| Cloudflare Cron Triggers added | **0** (webhook-driven + shared sweep) or +1 if dedicated cron | 0 | 0 now; same as Option A after migration |
| Total Claude Code effort | ~1–2 thread-days | ~0.5–1 thread-day | ~1.5–3 thread-days (throwaway work) |

## Cost at scale

Projects now: **28** (`ls */docs/cost.toml | wc -l`, 2026-12-02), so 5x is
**140** projects and 100x is **2,800** projects. All estimates below assume
`jimhillr/monorepo` on GitHub has returned to **private** (GitHub Free: 2,000
Actions minutes/month) and that every project uses `jimhillr-reviewer[bot]`
within Jim's chosen scope.

### Accepted option (Option A: `forge/reviewer` Cloudflare Worker, webhook-driven)

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 28 | $0 (Workers Free; 0 GitHub Actions min/mo) | Cloudflare Cron Triggers at 3 of 3 budgeted / 5 free (0 added if webhook-driven); Workers 7 of 25 budgeted; ~150–500 Worker req/day of 100,000/day (0.5%) | ~1–2 thread-days once (~$2–$4 of $25/mo budget), then ~$0/mo |
| 5x | 140 | $0 (Workers Free; 0 GitHub Actions min/mo) | Workers requests ~1,000–3,000/day of 100,000/day (3%); GitHub App rate limit 5,000 req/hr (~100 PRs/day uses <5%) | ~1–2 thread-days once, then ~$0.50/mo for rule updates |
| 100x | 2,800 | $0–$5 (Workers Paid at $5/mo if account-wide requests pass 100,000/day) | Account-wide Workers requests (reviewer alone ~20,000–60,000/day at ~2,000 PRs/day; combined with merger and product Workers crosses 100,000/day) and GitHub App 5,000 req/hr rate limit | ~1–2 thread-days once, then ~$2/mo for rule maintenance |

### Contrast: Option B and Option C on private GitHub (without migrating off Actions)

| Scale | Projects | Option B (Actions cron) | Option C (event-driven Actions, pre-migration) | Tightest free limit |
| --- | --- | --- | --- | --- |
| Now | 28 | Exceeds 2,000 min/mo (1,440–2,880 min/mo for cron alone); stalls CI or ~$7–$15/mo overage at $0.008/min | $0 only while total repo CI + reviewer stays under 2,000 min/mo (reviewer alone uses ~600–1,200 min/mo, 30–60% of quota) | GitHub Free private Actions minutes (2,000/mo) |
| 5x | 140 | Stalls CI or ~$15–$30/mo overage | ~3,000–6,000 min/mo; stalls CI or ~$8–$32/mo overage | GitHub Free private Actions minutes (2,000/mo) |
| 100x | 2,800 | Stalls CI or ~$100+/mo overage | ~30,000+ min/mo; stalls CI or ~$224+/mo overage | GitHub Free private Actions minutes (2,000/mo) |

**What gives first as it grows, and what we would do then:**
Under Option A, our account-wide **3-trigger Cron budget** is already full
today (`forge/merger` uses 2, `forge/gate` declares 1), so building
`forge/reviewer` as **webhook-driven** (with any fallback sweep piggybacking
on `forge/merger`'s existing cron, or taking over its retiring `*/2` cron)
avoids hitting that limit at Now. At 100x (2,800 projects), account-wide
Cloudflare Workers Free requests (100,000/day) and GitHub's single-App rate
limit (5,000 req/hr) bind first; per our free-tier rule (stop rather than
pay), we would split product traffic across the multi-host architecture
(Forgejo / GitLab / GitHub in [roadmap Phase 3](../roadmap.md#near-term-phases-from-decision-0001))
or ask Jim for a decision record to enable Workers Paid ($5/mo for 10M
requests/month).

## Implementation steps

1. **Create GitHub App 3 (`jimhillr-reviewer`).** Jim creates the private App
   per [forge/docs/runbooks/github-apps.md](../runbooks/github-apps.md#app-3-jimhillr-reviewer)
   with webhook events `pull_request`, `check_suite`, and `status`, and stores
   `GITHUB_APP_KEY` (and webhook secret) as Cloudflare Worker secrets on
   `forge/reviewer`. App 3 supersedes the Gen-1 user-account human task
   (`issues/human/jimhillr-reviewer-account.md`, deleted in this PR; runbook
   marked superseded at
   [standards/docs/runbooks/jimhillr-reviewer-account.md](../../../standards/docs/runbooks/jimhillr-reviewer-account.md)).
2. **Wire the `auto-reviewer` role into the gate and `reviewers.toml`.** Add
   the narrow `auto-reviewer` grant to
   [`standards/reviewers.toml`](../../../standards/reviewers.toml) and update
   `forge/ci/gate` and `forge/merger` so `jimhillr-reviewer[bot]` counts only
   for Jim's 2026-12-02 scope (product-plane `change` PRs + green patch/minor
   Dependabot bumps outside `credential`/`minting` and pins) and never for
   human-review, red/orange, or protected changes
   ([decision 0005](0005-machine-identities.md) point 5). Because this edits
   `standards/reviewers.toml` (`minting` domain), Jim approves it.
3. **Build and deploy `forge/reviewer`.** Implement `forge/reviewer` (or a
   dedicated route/module inside `forge`) in Rust as a webhook-driven Worker
   with fallback sweep piggybacking on `forge/merger`'s existing cron (0 new
   Cron Triggers), `GET /version.json`, unit tests covering every allow/deny
   rule, a `docs/cost.toml` update, and a `DRY_RUN=1` verification pass before
   turning on live approvals.
4. **Retire legacy Gen-1 auto-review workflow and checks.** Remove
   [`.github/workflows/all-auto-review.yml`](../../../.github/workflows/all-auto-review.yml),
   [`standards/scripts/auto-review.sh`](../../../standards/scripts/auto-review.sh),
   and the retired `github-reviewer-account` / `rotate-reviewer-token` entries
   in [`standards/settings.toml`](../../../standards/settings.toml) once
   `forge/reviewer` is live (`issues/human/jimhillr-reviewer-account.md` is
   already deleted and
   [`standards/docs/runbooks/jimhillr-reviewer-account.md`](../../../standards/docs/runbooks/jimhillr-reviewer-account.md)
   is already marked superseded).

## Downsides

- **Option A (Cloudflare Worker):**
  - A Cloudflare outage pauses automatic approvals (fail-closed: Jim can still
    approve any PR manually, and nothing merges without approval).
  - Pure webhook delivery can miss an event during an outage or restart; a
    lightweight periodic sweep (reusing `forge/merger`'s existing cron or its
    retiring `*/2` trigger) is needed so eligible PRs aren't stranded.
  - Our repo-wide `cron_triggers` budget (3) is already full, so a dedicated
    cron trigger would require Jim to raise the budget to 4 (of 5 free) unless
    we stay webhook-driven or retire `forge/merger`'s redundant `*/2` cron.
  - App 3's private key lives as a Worker secret until `secrets/service`
    Secrets Store is live (same interim posture as App 2 on `forge/merger`).
- **Option B (GitHub Actions cron):**
  - Directly incompatible with returning GitHub to a private repo on GitHub
    Free: cron polling alone consumes 72–144% of the 2,000-minute monthly
    quota.
  - GitHub-only; leaves GitLab and Forgejo without auto-review.
- **Option C (Hybrid):**
  - Builds throwaway Actions workflow glue and requires handling App 3's
    private key twice (GitHub secret first, Cloudflare Worker secret later),
    delaying private-GitHub readiness while costing more total Claude Code
    budget than building Option A directly.

## Resolution (Jim, 2026-12-02)

All open questions were decided by Jim on 2026-12-02:

1. **Runner choice:** **Option A accepted** (`forge/reviewer` Cloudflare Worker
   on Workers Free).
2. **Trigger budget:** **Webhook-driven + fallback sweep on `forge/merger`'s
   existing cron** (0 new Cron Triggers; stays at 3 of 3 budgeted / 5 free).
3. **Gen-1 human task:** **Superseded by GitHub App 3 (`jimhillr-reviewer`)**;
   `issues/human/jimhillr-reviewer-account.md` deleted in this PR and
   [`standards/docs/runbooks/jimhillr-reviewer-account.md`](../../../standards/docs/runbooks/jimhillr-reviewer-account.md)
   marked superseded.
