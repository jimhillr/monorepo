# 0003. Backups and disaster recovery: recovery targets for everything that holds state, the repo on every forge, encrypted exports of Cloudflare data, and drills that prove a restore works

- Status: Accepted with the amendment below (Jim approves PR [#996](https://github.com/jimhillr/monorepo/pull/996); decided 2026-11-28 as repo-wide decision 0030 and moved here under [reliability decision 0001](0001-reliability-domain.md))
- Decided by: Jim (2026-11-28, chose "Offline copy only" on the decision card for the off-GitHub copy of the repo, over Workers KV bundles, a GitLab mirror or both; the rest is pending his review of the PR)
- Date: 2026-11-28
- Asked by: Jim
- Builds on: [0007](../../../standards/docs/decisions/0007-infrastructure-as-code.md) (IaC rebuilds what a
  provider covers), [0009](../../../standards/docs/decisions/0009-opentofu-state-http-backend.md) (state in
  D1), [0011](../../../standards/docs/decisions/0011-mint-secrets-by-workflow.md) (secrets are minted, not
  kept), [0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md) (product data in one
  D1, exportable per tenant), operate decision 0001 (incidents)

## Second amendment (Jim, 2026-12-08): no personal backup key

Jim chose to keep backups in private R2 with the key only in Cloudflare
Secrets Store, so he holds no key, password-manager entry or paper copy.
[Decision 0004](0004-backups-in-r2-with-a-key-nobody-holds.md) replaces
part 3, the backup key in part 4 and the D1 drill in part 5. Where this
record mentions Actions artifacts, `BACKUP_AGE_KEY` or a key kept by Jim,
decision 0004 wins.

## Amendment (Jim, 2026-11-28 16:17 UTC, and the reliability domain)

Jim, after the forges were mirrored: "I think if we have all this
mirroring we probably done need the #5 offline copy." Where the text
below differs, this section wins.

- **No offline copy.** Part 2's offline copy, its 90-day settings check
  and its runbook are dropped. The repo's copies off any one vendor are
  the gate's identical mains on GitHub and GitLab (forge decisions 0001
  and 0007), then on the self-hosted host, and nightly age-encrypted
  `forgejo dump` archives in an R2 bucket with a bucket lock, 30-day
  dailies and 1-year weeklies ([forge decision
  0002](../../../forge/docs/decisions/0002-hosting-direction-flux-oxide.md)).
- **Tier 0's recovery point is 0 for main.** For other branches and PR
  discussion it is up to 24 hours.
- **The weak spot is that every copy is online.** A compromised token or
  a bad sync could reach them all at once. Mitigations: mirrors that
  reject force pushes and deletes on main, a push-only token per mirror,
  a put-only R2 token with bucket locks, a weekly restore drill, and an
  alert when the forges' main SHAs drift.
- **Reliability owns it.** The backups project became part of the
  reliability domain ([decision 0001](0001-reliability-domain.md)): the
  inventory is [docs/backups/inventory.md](../backups/inventory.md), the
  requirements are RELY-001 to RELY-004 in
  [docs/requirements.md](../requirements.md), the work is the epic
  "Backups" in [docs/issues/](../issues/), and the restore steps are
  [docs/runbooks/disaster-recovery.md](../runbooks/disaster-recovery.md).
  Its rules join REL-207 in [uptime.md](../uptime.md).
- **Drill failures** open an incident under the operate domain's
  [incident process](../../../operate/docs/decisions/0001-incident-process.md).

## Context

Jim (2026-11-28):

> I haven't considered backups and disaster recovery yet. We need to make
> a plan for this and create a project for it.

Nothing in the repo is backed up on purpose today. Some things are safe by
accident (git history is on every clone; the tofu_state Worker keeps 10
versions of each stack), but no copy of anything lives outside the vendor
that holds it, no recovery target is written down, and no restore has ever
been tried.

### What holds state

The full inventory, with each item's owner, how it is rebuilt and its tier,
is [reliability/docs/backups/inventory.md](../backups/inventory.md). In short:

| What | Where | Can we rebuild it from the repo? |
| --- | --- | --- |
| The repo: all code, plans, decisions, issues, and the **cookbook content** (419 recipe files, the product and a future book) | GitHub, one repository, one owner account | It *is* the repo. GitHub is the single point of failure |
| Data branches: `evals-results`, `coverage-results`, `feedback-data` | GitHub | The first two regenerate from nightly runs; `feedback-data` (weekly fan feedback summaries) does not |
| Repo settings, rulesets, environments | GitHub | Mostly: the `github` IaC stack; the Default ruleset and a few settings are by hand (`standards/settings.toml`) |
| Secrets (GitHub secrets, Worker secrets) | GitHub, Cloudflare | No, by design: never in git or state. Infra Mint re-mints them from the bootstrap credentials |
| OpenTofu state | D1 `jimhillr-tofu-state` | Yes, by `tofu import`, slowly. The Worker keeps 10 versions; D1 Time Travel keeps 7 days |
| Product runtime data (flags, feedback, support, decisions 0018/0020/0021) | D1, planned | No: users wrote it |
| Pages and Workers config | Cloudflare | Yes: `wrangler.toml`, deploy workflows, the `cloudflare` stack |
| Analytics Engine events, Workers Logs | Cloudflare | No, and not needed: short-lived signals |
| Auth0 tenant config | Auth0 | Yes: the `auth0` stack |
| Auth0 users (cahokia and cookbook sign-ins) | Auth0 | No. Few users; they can sign up again |
| PostHog session replays | PostHog | No, and not needed |
| Domains | Squarespace | Registration, renewal and transfer lock are by hand |
| Accounts themselves (GitHub, Cloudflare, Auth0, PostHog, Squarespace, Claude) and their 2FA | Each vendor | No: losing one is the worst disaster on this list |
| Claude project setup and scheduled task prompts | Claude, prompts in `standards/docs/scheduled-tasks/` | Yes, from the prompts and `claude-setup.md` |

### What can go wrong

1. **The repo is lost or damaged**: the GitHub account is locked,
   suspended or compromised; the repository is deleted, or `main` is
   force-pushed or rewritten. Branch protection makes the last unlikely,
   not impossible.
2. **Cloudflare data is lost**: a bad migration, a bug or a person deletes
   D1 rows or a database.
3. **A vendor account is lost**: lost 2FA device, forgotten password,
   compromise or a vendor closing the account.
4. **A credential leaks or is lost**: handled by
   [rotate-a-secret.md](../../../standards/docs/runbooks/rotate-a-secret.md) and Infra Mint, not
   by backups.
5. **A region or vendor outage**: wait it out; we have no SLA to keep and
   the free tiers give us no second region.

### Constraints

- $0 and free tiers only, approved vendors first (AGENTS.md). Cloudflare
  R2 is on hold (it bills once enabled), and Cloudflare Artifacts needs
  Workers Paid, so neither is an option.
- No secret in git or OpenTofu state. The repo is **public**, so anything
  a workflow uploads as an artifact can be downloaded by any signed-in
  GitHub user: an export of user data must be encrypted before it leaves
  the runner.
- No local clone required: backups and drills run as workflows; only what
  must outlive our accounts lives with Jim.

## Decision

### 1. Recovery targets by tier

RPO is how much recent work we may lose; RTO is how long until it is back.

| Tier | What | RPO | RTO | How |
| --- | --- | --- | --- | --- |
| 0 | The repo, with the cookbook content first | 0 while GitHub is up (every clone and commit is a copy); up to 90 days if the GitHub account is lost | 1 day to read it again, 3 days to work in it again | Git history on GitHub, and an offline copy with Jim every 90 days |
| 1 | User data in D1 (tofu state now, product data when it lands) | 24 hours (minutes within 7 days via Time Travel) | 4 hours | D1 Time Travel, plus a nightly encrypted export kept 90 days as a GitHub Actions artifact |
| 2 | What we deploy (Pages, Workers, Auth0 config) | 0: built from the repo | 1 day | Redeploy from the repo: nightly CD and `infra-apply` |
| 3 | Secrets and credentials | none kept | 2 days, gated on Jim's approval | Bootstrap credentials by hand, then Infra Mint |
| 4 | Signals: Analytics Engine, logs, PostHog replays, eval and coverage results | accepted loss | none | Regenerate or do without |
| - | The accounts themselves | - | as fast as the vendor's recovery | Recovery codes kept offline by Jim |

The tier-0 RTO is longer than tier 1 because rebuilding GitHub (a new
account or repository, the Claude GitHub App, secrets re-minted) needs
Jim at several steps.

### 2. Copy the repo outside GitHub: an offline copy with Jim (chosen)

Every 90 days a settings check asks Jim to download the repo (github.com
> Code > Download ZIP, or `git clone --mirror` if he has git) to his own
computer or drive (offline-backup-copy.md (dropped, see the amendment)).
Nothing is built, and no vendor is added. The cost of this choice is the
RPO: if the GitHub account is lost, up to 90 days of work since the last
copy is lost with it, unless some other clone (an agent's sandbox is
short-lived, so not counted) has it. While GitHub is up, git history
already covers deleted files and branches.

Options weighed (each is $0):

| Option | Vendor | Free-tier headroom | Build effort | Notes |
| --- | --- | --- | --- | --- |
| **Offline copy only** (chosen) | none | - | none | RPO up to 90 days if GitHub is lost |
| Workers KV nightly bundles (was recommended) | Cloudflare (approved) | ~30% of KV storage, <1% of writes | 1 thread | RPO 24 hours; adds a KV-write credential |
| GitLab.com push mirror | GitLab (new vendor, needs sign-off) | Free plan, 10 GiB a project | 1 thread, plus Jim's sign-up | Browsable second home; another account to secure |
| Software Heritage "save code now" | Software Heritage (non-profit archive, no account) | Free | Small | Permanent public archive; restore is slow |
| GitHub only (forks, release assets) | GitHub | - | Small | Doesn't survive losing the GitHub account |

Revisit with the KV option if the 90-day RPO starts to hurt, for example
once the management app makes the cookbook change daily.

### 3. Export Cloudflare data every night, encrypted

A nightly `backups-nightly.yml` job runs `wrangler d1 export` for every D1 database bound in a
`wrangler.toml` and encrypts each file with
[age](https://age-encryption.org) to a public key committed in
`reliability/keys/backups.age.pub`. The encrypted file is uploaded as a
GitHub Actions artifact kept 90 days (the maximum, and free for a public
repo). Only Jim's private key, kept offline and as the `backups`
environment secret `BACKUP_AGE_KEY` for the drill, decrypts it. tofu
state is already ciphertext; product data in decision 0021's shared D1
will not be, which is why every export is encrypted from the start.

D1 Time Travel (7 days on Free) stays the first resort for a recent
mistake; the artifact covers older ones and the loss of the database.

### 4. Keep what must outlive our accounts with Jim

Two human tasks, each with a runbook:

- **Account recovery codes**: save the 2FA recovery codes (or a second
  passkey) for GitHub, Cloudflare, Auth0, PostHog, Squarespace and Claude
  in Jim's password manager and on paper, and re-check yearly.
- **The backup key**: make the age key pair, keep the private key
  offline, store it as `BACKUP_AGE_KEY`, and commit the public key.

And one settings check every 90 days: **the offline copy** of part 2,
so the cookbook survives losing both GitHub and Cloudflare.

### 5. Prove restores with drills

- **Monthly restore drill** (`backups-drill.yml`): download the newest
  D1 artifact, decrypt it, load it into a local SQLite database and run
  `PRAGMA integrity_check` and a row count. The offline copy is checked
  by Jim when he answers its settings check (its `cookbook/content`
  folder has recipes). A failure opens an incident (operate decision 0001) and an
  issue file. These checks become the evals for the project's
  requirements.
- **Yearly tabletop drill**: Jim and an agent walk through
  [disaster-recovery.md](../runbooks/disaster-recovery.md) for "the GitHub
  account is gone" and fix whatever is wrong on the day.

### 6. Auth0 users, PostHog, analytics: accept the loss

The Auth0 tenant config is in IaC. Its few users can sign up again, and an
export of their emails would be personal data to protect for little gain,
so we don't back them up. Revisit when a product has users who pay or who
would lose their own data with their account.

## Consequences

- The reliability domain owns the jobs, drills and inventory (the
  amendment). Its work is the epic "Backups" in `reliability/docs/issues/`.
- A new secret (`BACKUP_AGE_KEY`) and a new GitHub environment
  (`backups`) are credential changes: they apply only after Jim approves
  the `infra-credentials` run (decision 0010).
- Every new stateful resource (a D1 database, a KV namespace, a data
  branch) is added to `reliability/docs/backups/inventory.md` with its tier in the
  same PR; phase 2 adds an audit check that fails a D1 database or KV namespace
  named in a `wrangler.toml` or the `cloudflare` stack with no inventory row.
- Restores are documented once, in
  [disaster-recovery.md](../runbooks/disaster-recovery.md), and tested by
  drills instead of trusted.
- Cost: $0 a month. Actions minutes (about 2 minutes a night, free on
  a public repo) are recorded in `reliability/docs/cost.toml` when the export
  job lands.

## Cost at scale

Projects now: 28 (`ls */docs/cost.toml | wc -l`, 2026-11-28, counting
`backups`). "Implemented everywhere" means every project's D1 data is in
the nightly export and the drill, and the repo holds every project.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 28 | $0 | D1 rows read, under 1,000 of 5,000,000 a day (<1%) for the nightly export of `jimhillr-tofu-state` | 2 PRs once (export job, drill, inventory check), then about $0.25 a month for drill failures |
| 5x | 140 | $0 | D1 rows read, about 140,000 a day (3%), assuming 1,000 rows a project in decision 0021's shared D1 | 2 PRs once, then about $1 a month |
| 100x | 2,800 | $0 | D1 rows read, about 2,800,000 a day (56%); the shared D1's 500 MB a database limit binds before backups do | 2 PRs once, then about $10 a month, 40% of the budget |

Why $0 stays $0: Actions minutes and artifact storage are free on a
public repository at any scale, encryption (age) and git are free tools,
the offline copy is Jim's own disk (the repo is about 7 MB now, under
1 GB at 100x), and no vendor is added. What gives first is D1 reads:
past about 4,500 projects the nightly full export would pass 5,000,000
rows a day, so we would export each tenant's tables on a rota (a seventh
of them each night) rather than pay for Workers Paid. Estimates are not
spend and never go in the financial ledger.

## Revisit

- If the repo goes private: Actions artifacts and minutes count against
  the free private quota.
- If losing up to 90 days of work is no longer acceptable: build the
  Workers KV nightly bundle from part 2's table.
- If R2 becomes usable without a payment method.
- When a product's users can lose their own data (Auth0 users, uploads).
