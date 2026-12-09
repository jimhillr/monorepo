# 0002. Hosting direction: Flux now, Oxide in ten years

- Status: Accepted (Jim, 2026-11-28 17:09 UTC: "I accept source control decisions")
- Date: 2026-11-28
- Deciders: Jim
- Vendor: Jim approved RunOnFlux (https://runonflux.com/) as a new vendor on 2026-11-28 at 16:13 UTC, and confirmed it's RunOnFlux, not Flux CD.
- Number: project-local, like homer/docs/decisions. Drafted in the project thread as repo-wide 0034.
- Lands in: this project, `forge/`.
- Related: forge 0001 (provider-agnostic processes, self-hosted Forgejo as the third git host), 0030 (backups, now [reliability decision 0003](../../../reliability/docs/decisions/0003-backups-and-disaster-recovery.md)), 0010 (credentials), the vendor rule in AGENTS.md.

## Context

Decision 0033 needs a self-hosted Forgejo as the third git host, and it is the product stream's home. Jim, 2026-11-28: "Could I run this forgejo on flux infrastructure? It is distributed and gives me a path toward onboarding my own self hosted infra. Lets include in our 10 year plan that we will be hosting all of this on oxide computer via flux but for now we will just used shared computer via flux."

Jim confirmed "Flux" means **RunOnFlux / FluxCloud** (https://runonflux.com/), the decentralized cloud where you can later run your own FluxNodes.

## What the stacks are

**FluxCloud**, from docs.runonflux.com and cloud.runonflux.com:
- Docker apps run on at least 3 instances on independent FluxNodes.
- With "synchronize data" (primary/standby `g:` storage), "only one server runs the application actively", and a standby takes over "using the synchronized data state". The replication method and failover timing are not documented.
- Pricing, in USD a month: CPU $0.15 per 0.1 core, RAM $0.05 per 100 MB, SSD $0.02 per GB, $2 per enterprise port, $4 for scoped deployment (pinning to chosen nodes), and $0.99 minimum. There's 20% off for small apps and 5% off when paying in FLUX.
- It accepts FLUX and fiat. Login is wallet-based (ZelID, MetaMask, WalletConnect).
- There is no app SLA. Nodes must keep about 97% uptime.

**FluxNodes (running your own):**

| Tier | Collateral | CPU | RAM | Disk | Bandwidth |
| --- | --- | --- | --- | --- | --- |
| Cumulus | 1,000 FLUX | 2c/4t | 8 GB | 220 GB | 25 Mbit/s |
| Nimbus | 12,500 FLUX | 4c/8t | 32 GB | 440 GB | 50 Mbit/s |
| Stratus | 40,000 FLUX | 8c/16t | 64 GB | 880 GB | 100 Mbit/s |

Every tier needs a public IP and must pass a benchmark. Node operators earn FLUX rewards. ArcaneOS nodes also get 80% of app revenue.

**Oxide Computer:**
- A rack-scale "cloud computer" you own: up to 24 second-gen sleds (each up to 192 cores and 1.5 TiB RAM), with a cloud-like API and console for VMs.
- Oxide suggests starting with 16 sleds.
- Power is 15 to 30 kW, 3-phase. It weighs about 1,145 kg, so it needs a data centre or colo.
- No public price ("Contact sales"). Our estimate is $500k or more for a starter rack, plus colo at about $2k to $5k a month. These are estimates, not quotes.

## Decision

1. **Now (years 0 to 1): Forgejo on FluxCloud shared compute.**
   - One app: Forgejo with SQLite on `g:` primary/standby storage, a Forgejo runner, and a `cloudflared` sidecar.
   - The Cloudflare Tunnel only makes outbound connections, so there are no paid ports and no public IP. Cloudflare Access fronts the web UI and git, with an Access service token for agents. Our own domain sits on Cloudflare, so FluxCloud's domain support doesn't matter.
   - **No production secrets on Flux.** Nodes are run by third parties on their own disks. Forgejo's database holds only the agent token and webhook secrets for the gate. Deploys never run on Flux. After the gate mirrors main, deploys run from GitHub or GitLab CI, or from Cloudflare Workers Builds.
   - The CI runner runs only our own code and has no deploy secrets. Its job isolation (no Docker-in-Docker on Flux) is accepted, given that.
   - **Data safety:**
     - The gate mirrors main to GitHub and GitLab on every merge.
     - A nightly `forgejo dump` is age-encrypted and stored off Flux. That's the backups project's offline copy, with no R2 because R2 bills.
     - A weekly restore drill runs in the conformance suite.
     - A primary/standby failover can lose open PR branches and comments since the last sync. We accept that, because decisions live in files and agents can re-push branches.
   - **Payment in fiat, in USD, not FLUX.** The ledger records actual USD spend. Holding or paying in FLUX would expose us to the crypto price and needs Jim's money decision first (decision 0016, the EIN and separate account).
   - FluxCloud is a new vendor, approved by Jim on 2026-11-28. It replaces the VPS option in forge 0001.
2. **Years 1 to 3: our own FluxNodes.** Once there's revenue to cover it, run 1 to 3 Cumulus or Nimbus nodes in a colo, since Jim doesn't work locally. Pin Forgejo and later services to them with scoped deployment ($4 a month), and keep at least one replica on the wider network for geographic redundancy.
   - Trigger: monthly hosting spend above $100, or two products with revenue.
   - Collateral (1,000 or 12,500 FLUX) is a crypto holding. It needs its own money decision and a ledger entry at USD cost.
3. **Years 3 to 10: an Oxide rack in a colo, run through Flux.** FluxNodes run as VMs on the rack, alongside plain VMs for services that don't fit Flux's model, such as large databases.
   - Trigger: monthly cloud and hosting spend above about $20k, or a business case where owning beats renting over 5 years.
   - Cloudflare stays at the edge: DNS, Tunnel, Access, Workers.
4. **Exit rules at every stage.** Everything stays portable. Forgejo, CI and the gate are defined in the repo (forge 0001), so any stage can move back to a VPS or a public host within a day. A conformance failure for 7 days on Flux sends the product stream back to a public host at 20 PRs a day.

## Trade-offs

| | FluxCloud shared now | Own FluxNodes | Oxide via Flux |
| --- | --- | --- | --- |
| Cost | About $5 to $8 a month for 2 vCPU, 4 GB and 40 GB | Hardware $500 to $1,500 a node, colo, and FLUX collateral | $500k+ for the rack (estimate), plus $2k to $5k a month colo |
| Ownership | None. Third-party nodes | Our hardware, on Flux's network | Fully ours |
| Reliability | 3 replicas, no SLA, undocumented failover | Better, because we control the nodes | Best, but a single site unless paired with Flux replicas |
| Data control | Third parties hold the disks, so no secrets go on it | Ours, except for the off-site replicas | Ours |
| Upkeep | Low (container only) | Medium (hardware, OS, node benchmarks) | High (facility, power, staff) |
| Maturity | Niche, crypto-native, wallet login | Same | Oxide is solid and enterprise-grade. Flux on top adds little once we own the rack. |
| Payment | Fiat or FLUX | FLUX collateral, with earnings in FLUX | Fiat |

Our main concern is the Oxide stage. Once we own a rack, Flux's value (other people's spare machines) mostly disappears. Flux's replicas could still give off-site redundancy and earn revenue from spare capacity. The 10-year plan keeps "via Flux" as the default, and re-checks it at the year-3 trigger.

## Cost (cost-at-scale rule)

| Scale | Cost |
| --- | --- |
| Now | About $5 to $8 a month on FluxCloud. GitHub and GitLab stay at $0. |
| 5x projects | About $15 to $30 a month (bigger app, second runner) |
| 100x projects | About $60 to $150 a month on FluxCloud. That's when own nodes are worth it at about $100+ a month, with hardware and collateral up front. |

## Downsides

- FluxCloud's state sync for a stateful app isn't documented. Phase 0 must prove it with a kill-the-primary drill before any real work lands there.
- Wallet-based login: recovery depends on keeping the wallet's seed safe. That goes in the account-recovery-codes runbook (0030).
- Exposure to the FLUX token price if we ever pay in FLUX or post collateral.
- No SLA. The product stream depends on failover to a public host.

## Challenger: Diffinery on our own Cloudflare account

Diffinery (diffinery.com, Apache-2.0, early access, about 85 GitHub stars) is an open-source forge built for AI agents. It runs entirely on Cloudflare: Workers, Durable Objects, D1 and R2.

What it offers:
- GitHub Actions-compatible CI on 4 vCPU runners;
- required approvals and checks, auto-merge and a merge queue;
- one account per agent, where agents "can't push to protected branches";
- a REST API, a gh-compatible CLI and an MCP server;
- import from GitHub, including PRs, reviews and branch protection.

It would use an already-approved vendor (Cloudflare) instead of adding FluxCloud. Its cost is Workers Paid at $5 a month, which also unlocks Cloudflare Artifacts.

Concerns:
- It's very new and its maintainers are unknown.
- R2 bills once enabled, which decision 0030 avoided on purpose.
- It puts the git host on the same vendor as our deploys.

**Proposal:** phase 0 runs the conformance suite against both Forgejo on FluxCloud and Diffinery on a sandbox Cloudflare account. The one that passes more cases, at lower upkeep, becomes the third host. Flux stays the 10-year direction either way.

Jim, 2026-11-28 16:15 UTC: yes to a Diffinery vs Forgejo-on-Flux head to head in phase 0.

## Persistence in the Forgejo-on-Flux design

Forgejo keeps everything in one data directory (`/data`), which sits on a Flux volume:

| Data | Where in `/data` | Loss if the node dies |
| --- | --- | --- |
| Git repos (all branches, tags, PR heads) | `git/repositories` (bare repos) | main: none, because the gate mirrors it to GitHub and GitLab on each merge. Other branches: since the last sync or the nightly dump. |
| Database (users, PRs, comments, reviews, tokens, webhooks) | `forgejo.db` (SQLite) | Since the last sync or the nightly dump |
| LFS objects and attachments | `lfs`, `attachments` | Same. We barely use LFS. |
| Actions logs and artifacts | `actions_log`, `actions_artifacts` | Accepted loss |

The layers, from fastest to slowest:
1. **The live volume** on the active Flux node's SSD.
2. **Flux primary/standby (`g:`) sync** to 2 standby nodes, so only one copy runs at a time. Flux's docs don't say how it syncs (reportedly Syncthing, unverified) or how much it lags. File-level copying of a live SQLite file can capture a half-written state. SQLite runs in WAL mode, and phase 0 checks a restored standby with `PRAGMA integrity_check`.
3. **Mirrors of main** to GitHub and GitLab, written by the gate on every merge.
4. **A nightly `forgejo dump`** (repos, database, LFS and attachments in one archive). It's age-encrypted to a post-quantum key held only in Cloudflare Secrets Store ([reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)) and uploaded to an R2 bucket with a bucket lock (see "Immutable backups in R2"). That keeps it off Flux, and no token can delete it during the lock period. Jim chose this over the GitLab package registry on 2026-11-28.
5. ~~The 90-day offline copy that Jim downloads (decision 0030).~~ Dropped by Jim on 2026-11-28 at 16:17 UTC, because mirroring covers it.

**Weak spot this leaves:** every remaining copy is online and written by automation. A compromised gate token, or a bad sync, could wipe or overwrite them all at once. Mitigations that replace the offline copy:
- Mirrors are append-only. The gate never force-pushes, and main on every host rejects force pushes and deletes. The conformance suite checks this.
- Each mirror uses its own token, scoped to push only, with no admin or delete rights.
- The backup upload uses a separate token that can only add packages, not delete them. Retention runs as a manual job for Jim.
- A weekly restore drill proves a dump restores. Alerts fire when any mirror's main SHA differs from the gate's.

Targets: recovery point is 0 for main and at most 24 hours for everything else, with the sync lag measured in phase 0. Recovery time is under 1 hour: redeploy the app on Flux and restore the latest dump.

If phase 0 shows the `g:` sync is unsafe for SQLite, there are two options. One is Postgres on Flux's shared database offering, which hasn't been reviewed yet. The other is to run one instance with no standby and rely on the nightly dump plus mirrors.

## Head-to-head criteria (phase 0)

Forgejo on FluxCloud and Diffinery on a sandbox Cloudflare account each run:
- the forge 0001 conformance suite;
- a kill-the-primary drill (Forgejo) or a regional failure drill where possible (Diffinery);
- a full backup and restore;
- one week of the product stream's projected load: 150 PRs a day, scripted on the sandbox.

Each one is scored on cases passed, data lost in the drills, upkeep hours a week, cost at now, 5x and 100x, and how easy it is to leave.

Diffinery's persistence is Cloudflare-managed: Durable Objects (strongly consistent), D1 and R2. That's likely stronger durability for less upkeep, but R2 bills once enabled, and everything depends on one vendor.

## Immutable backups in R2 (Jim's idea, 2026-11-28 16:24 UTC)

Jim: the self-hosted forge could write static backups to an R2 bucket. S3 is out, because there's no AWS.

**Proposal:** replace the nightly GitLab package-registry backup with an R2 bucket that has a **bucket lock** (Cloudflare R2 bucket locks, available since March 2025). Objects can't be deleted or overwritten during the lock period, even with a valid token. That closes the "compromised token or bad sync wipes every online copy" gap left by dropping the offline copy.

- **Writer:** a nightly job on the Forgejo host runs `forgejo dump`. That's the self-hosted advantage, because it can dump the database, PRs and attachments, not just git. The dump is age-encrypted to its own post-quantum key, held only in Cloudflare Secrets Store (reliability decision 0004), and uploaded with an R2 token scoped to put only, on this one bucket.
- **Retention:** dailies are locked for 30 days and weeklies for 1 year. A lifecycle rule deletes objects after their lock expires (dailies at 35 days, weeklies at 400 days).
- **Checks:** a weekly restore drill, and an alert if no new object appears in 26 hours.
- **Vendor:** Cloudflare, which is already approved. Turning R2 on needs a payment method on the Cloudflare account, and decision 0030 avoided R2 for that reason. A $1 billing alert goes with it.
- **Independence:** if Diffinery wins the head to head, it already runs on R2, so the backups should live in a separate Cloudflare account to stay independent.

**Cost** (R2: $0.015 per GB-month, 10 GB a month free, no egress fees). This assumes a 0.5 GB dump now, which is unmeasured, so phase 0 measures it. About 30 dailies and 52 weeklies are kept.

| Scale | Data held | Cost |
| --- | --- | --- |
| Now | About 40 GB | About $0.45 a month |
| 5x projects | About 200 GB | About $3 a month |
| 100x projects | About 4 TB with full dumps | About $60 a month. Switching to deduplicated backups (restic) brings it to about $2 to $5 a month. |

R2 versus the GitLab registry: R2 locks are real immutability, there's no tie to a git host, and restores are straightforward. GitLab's registry is free but can be deleted by a token with enough rights. **Decided (Jim, 2026-11-28 17:09 UTC): R2 with a bucket lock is the backup layer**, replacing the nightly GitLab registry backup.
