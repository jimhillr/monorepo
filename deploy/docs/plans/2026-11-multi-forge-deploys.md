# Design: deploys in a multi-forge world

- Status: Accepted with decision 0001 (Jim, 2026-11-28: new deploy domain, auto-rollback then pin, zero-downtime checks; CI on each forge's runner and CD centralized, under a hard cost cap)
- Date: 2026-11-28
- Requested by: Jim ("How does that affect deployments of infra and app code? Do we need a deployment domain and how do we ensure we don't have race conditions or conflicting deploys?")
- Goes with [decision 0001](../decisions/0001-deploy-domain.md)
- Builds on: forge decisions 0001 (provider-agnostic processes) and 0002 (Flux now, Oxide later), the gate plan `forge/docs/plans/2026-11-gate-merges-on-approval.md`, standards decision 0009 (tofu state HTTP backend), decision 0010 (credential changes)
- Read from: the GitLab import of the monorepo at `b6d67d6` (!12): `.github/workflows/*`, `standards/scripts/deploy-check.sh`, `tofu_state/`, `infra/`

## The short answer

1. **Multi-forge breaks today's deploy model**, because today "a push to main" means "deploy", and soon main gets pushed to three hosts. Our only serialization (the GitHub `infra` concurrency group) is local to one host. Left alone, we'd get triple deploys, concurrent infra applies, and an old commit overwriting a new one.
2. **Yes, we need a deployment domain.** Forge decides *what lands on main*. Deploy decides *what runs in production, in what order, and how to undo it*. They meet at one interface: the gate's numbered list of landed commits. Folding deploys into forge would make the "dumb pipes" project hold production credentials and rollback authority.
3. **The design: "forges merge, the deploy domain releases."** Following Jim's rule that each domain picks its own compute (2026-11-28), deploys leave forge runners entirely:
   - Forge sends one neutral event, "the gate landed commit X as number `seq`", to the deploy Worker over a service binding. The gate numbers every commit it lands, and that number is the single source of truth for order.
   - `jimhillr-deploy`, a Cloudflare Worker we own, takes the event. One Durable Object per target hands out **leases** with a fencing token, and refuses any deploy whose `seq` is older than what's live, unless it's a recorded rollback.
   - A Cloudflare Workflow runs each deploy step by step. Workers and Pages deploys are plain Cloudflare API calls, using the build the merge checks already made. OpenTofu needs a real binary, so CD dispatches each infra run as a job to the primary forge's free runner, under the lease.
   - OpenTofu keeps its lock in `tofu_state`, and that lock is tied to the deploy lease. A plan is made under the lease and applied under the same lease.
   - Rollback re-points a target to a version Cloudflare already keeps (Workers versions, Pages deployments) and **pins** it, so nothing rolls it forward until Jim unpins.
   - App deploy tokens leave every forge and live only in the deploy Worker's secrets. Infra tokens stay where they are today, on the primary forge's protected `infra` environment.
   - **Hard cap: $0.** Everything runs on Cloudflare's Free plan, where limits fail instead of billing, and on forges' free minutes, which run out instead of billing. No payment method is needed (Jim, 2026-11-28: a hard $10 cap only if it can be enforced).
4. **Until that's live, only one host deploys.** That's GitHub when it's back, exactly as today. GitLab gets deploys only at unblock level 3, and I recommend level 3 waits for the deploy service instead of copying Cloudflare tokens to GitLab.

## 1. What deploys today

| What | Trigger | Serialized by | Source |
| --- | --- | --- | --- |
| App deploys (Pages, Workers, game web builds) | `push-main.yml` on every push to main, for affected projects | Nothing. It has no concurrency group, on purpose, because GitHub cancelled pending runs. `deploy-check.sh` skips a run whose commit is no longer the newest for that project. | `mise run deploy` → `wrangler pages deploy` or `wrangler deploy` |
| Nightly redeploy of every deploying project | `weekly-cd.yml`, 10:30 UTC | `deploy-check.sh` | same |
| Rollback | `push-main.yml` run by hand with `project` and `ref` | Nothing | same |
| Infra (Cloudflare, Auth0, GitHub stacks) | `infra-apply.yml` on `infra/**` | GitHub concurrency group `infra`, plus the OpenTofu lock in `tofu_state` | `infra/scripts/tofu.sh` |
| Credential-level infra | `infra-apply.yml` apply-credentials, `infra-mint.yml` | `infra` group plus Jim's `infra-credentials` environment approval | same |
| State Worker | `tofu-state-deploy.yml` | `infra` group | `mise run deploy:worker` |
| Drift check | `infra-drift.yml`, Mondays | `infra` group | `tofu.sh drift` |
| pane health refresh | `pane-redeploy.yml` after main, nightly CI and CD | `pane-redeploy` group, cancel in progress | |

The good news: **the most dangerous part is already outside any forge.** OpenTofu state and its lock live in the `jimhillr-tofu-state` Worker on D1, and PR plans run with `-lock=false` and a read-only password. Deploy logic is already in `mise` tasks.

### Races we already have, on one host

These exist on GitHub today and get worse with more hosts:

1. **Check-then-act in `deploy-check.sh`.** Two back-to-back merges, A then B, both touching cookbook. A's run checks first ("A is the tip"), B lands, B's run checks and deploys, then A's run, which passed its check a minute earlier, finishes its `wrangler pages deploy` last. A is now live, and B isn't. The check and the deploy aren't atomic.
2. **Weekly CD versus a push.** Weekly CD deploys main's tip at 10:30. A push at 10:31 deploys the newer tip. Whichever upload finishes last wins.
3. **Hand rollbacks aren't sticky.** A rollback through `workflow_dispatch` lasts until the next push or the next weekly CD quietly rolls forward to the commit we rolled back from.
4. **Stuck state locks don't expire.** `tofu_state` locks have no lease time. A runner killed mid-apply leaves the lock until someone runs `tofu force-unlock`.
5. **Infra and app order isn't enforced.** A commit that adds a D1 binding in `infra/` and a Worker that uses it runs `infra-apply` and `push-main` at the same time. The Worker can go live before its binding exists.

## 2. What multi-forge changes

Forge decision 0001 says the gate is the only writer of main and pushes main to every host. Each host's CI then sees "a push to main". So:

| Change | Effect if we do nothing |
| --- | --- |
| main is pushed to 3 hosts | 3 sets of `push-main` and `infra-apply`: triple deploys and concurrent applies |
| Concurrency groups and GitLab `resource_group` are per host | GitHub's `infra` group can't see a GitLab apply. Only the tofu lock stands between them, and it doesn't cover ordering or app deploys. |
| Mirrors lag the primary by up to 5 minutes (case 8) | `deploy-check.sh` fetches `origin`, which is that host's main. On a lagging mirror, an old commit looks like the tip and deploys. |
| Failover moves the primary | Two hosts can both believe they're primary for a while (split brain). Both deploy. |
| Deploy credentials (25 names, `CLOUDFLARE_API_TOKEN` etc.) | Copied to every host that might deploy, multiplying where a leak can happen |
| GitHub environments hold deployment records and Jim's approvals | Not on GitLab Free (no protected environments) or Forgejo the same way. pane loses its record of what's live. |
| Write budgets (150 writes an hour per host) | GitHub deployment records and statuses cost writes. Three hosts' deploy jobs triple them. |
| The forge itself is a deploy target (Forgejo on Flux, the gate Worker) | A host can't safely deploy itself, and the gate can't merge its own fix if it's broken |

Two things don't change: Cloudflare is still the only runtime for apps, and Flux runs only the self-hosted forge. Never Azure or AWS.

## 3. Requirements

1. **One source of truth for what's deployable.** A commit is deployable only if the gate landed it on main and CI passed for it. Nobody infers that from "a push happened on some host".
2. **Mutual exclusion per target**, across every host, with expiry, so a dead runner can't block forever.
3. **Monotonic order.** A target never moves to an older commit, except through a recorded rollback.
4. **Idempotent.** Running the same deploy twice, from two hosts, or after a crash, ends in the same state.
5. **Infra before the apps that depend on it**, for the same or a later commit.
6. **Rollback that sticks**, is fast, and doesn't need a rebuild.
7. **Fails closed.** If the coordinator is down, nothing deploys, and Jim has a break-glass runbook.
8. **No new secrets in git or tf state.** Fewer copies of deploy credentials, not more.
9. **Within the write budgets.** Deploys shouldn't write to any forge at all, if we can help it.
10. **Agents never merge, and never deploy outside this flow.**

## 4. Options considered

| Option | How it works | Verdict |
| --- | --- | --- |
| A. Primary host's CI deploys, as now | Only the primary renders deploy jobs. Rely on per-host concurrency. | Rejected as the end state. It has no protection during failover or split brain, it still has the check-then-act race, and rollbacks aren't sticky. **It's the interim rule** until C is live. |
| B. Lease service, every deploy still runs in the deployer forge's CI | `jimhillr-deploy` orders and locks. CI on one deployer host does every deploy while holding a lease. | Rejected, because app deploys then keep Cloudflare tokens on a forge. C keeps only the rare tofu runs there. It's the fallback if the Free plan's CPU limit blocks API deploys (section 11). |
| C. Central CD on Cloudflare Free, borrowing a forge runner for tofu | Leases, ordering, app deploys and rollback run on Cloudflare Free. Forges run CI on their own runners and send one event. tofu runs as a job CD dispatches to the primary forge's free runner. | **Recommended, and chosen** (Jim, 2026-11-28: "run our ci on each forge's runner, but we need to centralize the cd"). It fixes every race above, works the same whatever the forges are, and costs $0 with hard limits. |
| C2. Same as C, with Cloudflare Containers or a fixed-price VPS for tofu | Containers need Workers Paid, which has no spend cap and lifts the free hard limits on every Worker in the account. A VPS is a new vendor holding infra tokens. Flux can't hold infra tokens at all (secrets stance rule 9). | Rejected for now on cost and the hard-cap rule. A VPS is the fallback if forge minutes run out. |
| D. Each host's native environments | GitHub environments, GitLab environments, Forgejo equivalents | Rejected. They differ by host and tier, GitLab Free lacks protected environments, and they don't coordinate with each other. |
| E. Argo CD, Flux CD (the GitOps tool) or Spinnaker | Pull-based deploy controllers | Rejected. They target Kubernetes. Our runtime is Cloudflare Workers and Pages. They'd add a cluster to run a cluster tool. |
| F. Terraform Cloud or Spacelift for infra | Hosted runs and locks | Rejected. It's a new vendor holding our state and credentials, against the secrets rule, and it only covers infra. |

## 5. The recommended design

### 5.1 Source of truth: the gate's landed list

The gate already records every merge in D1 for pane's acknowledgement queue. It adds one field: **`seq`**, a number that goes up by one for every commit it lands on main, on any host. One gate, one main, one sequence.

`jimhillr-deploy` reads the landed list, through a Cloudflare service binding to the gate (no public call, no forge call). A deploy request names a `seq`, and the service checks the commit SHA matches the gate's record. A commit the gate didn't land, such as one pushed by hand during break-glass, needs Jim's override record.

Before the gate is deployed (forge phase 2), the primary host's main is the sequence. That only works with one deployer host, which is the interim rule.

### 5.2 Targets

A **target** is one thing that has a live version:

- each project with `DEPLOY_URL` (for example `cookbook/cloudflare`, `sparkhill/blue_eel_cloudflare`);
- `infra` (all stacks, one target, just as the `infra` concurrency group covers all of them today; per-stack targets later if it gets slow);
- `infra-credentials` (Jim-approved, decision 0010);
- the platform's own pieces: `tofu_state`, `forge/gate`, `deploy` itself, and the self-hosted forge on Flux.

`deploy/targets.toml` lists them, generated from the projects' `mise.toml` and checked for drift, with each target's `depends_on` (for example, a Worker depends on `infra`) and its `kind` (`workers`, `pages`, `tofu`, `flux-app`).

### 5.3 Leases with fencing tokens

`jimhillr-deploy` is a Cloudflare Worker with one Durable Object per target. A Durable Object handles one request at a time, so "check and take" is atomic, which `deploy-check.sh` can't be.

| Call | What happens |
| --- | --- |
| `acquire(target, seq, sha, holder)` | Grants a lease of 15 minutes and returns a **fencing token**, a number that goes up on every grant. It refuses with `superseded` if `seq` is at or below the target's live `seq` (the job exits green: nothing to do). It refuses with `wait` if a dependency hasn't reached this `seq`, or `pinned` if the target is pinned, or `held` if someone else holds the lease. |
| `renew(token)` | Extends the lease by 15 minutes. The deploy script renews every 5. |
| `check(token)` | Confirms the token is still the current one. The script calls it right before the step that makes a version live. |
| `complete(token, result, version_id)` | Records the result and Cloudflare's version ID, and sets live `seq` on success. |
| Lease expiry (Durable Object alarm) | Marks the target `unknown`. The next acquire must verify what's actually live before it deploys. |

Coalescing: if commits 41, 42 and 43 all change cookbook and land in one gate train, only 43 deploys. 41 and 42 get `superseded`. This is what `deploy-check.sh` tries to do today, made atomic.

**Fencing at the switch.** Cloudflare's API doesn't accept our token, so the deploy is split so the switch is one small step:

- Workers: `wrangler versions upload --tag seq-43 --message <sha>` (not live), then `check(token)`, then `wrangler versions deploy <version>@100%`. Afterwards, the script reads the active deployment and confirms it's our version.
- Pages: upload a preview deployment, `check(token)`, then promote that deployment to production through the API (the same call as Pages rollback). Then confirm.
- If the confirm finds a different version live, the script reports `conflict`, and the service pages Jim through the monitoring path (decision 0023). That should never happen, and it would mean someone deployed outside the flow.

A slow runner whose lease expired fails its `check` and never switches. That closes the gap left by the check-then-act race.

**Auth.** Only the deploy domain's own Workflows call `acquire`, through a service binding, so there's no public lease API to protect. In the interim (option A or B), a forge CI job would prove itself with the host's OIDC ID token (GitHub `id-token: write`, GitLab `id_tokens:`), limited to `ref = main` on the one deployer host.

### 5.4 No forge deploys: the boundary with forge CI

Agreed with the forge CI redesign thread (2026-11-28, `/mnt/project-files/forge/ci-design/`):

- **Forge CI owns the merge checks**: audit, ci and evals per project, gitleaks, SAST, osv-scanner, the PR summary, Lighthouse and e2e against a local build, and the gate job.
- **Deploy owns everything after merge**: push-main deploys, weekly CD, `tofu-state-deploy`, infra apply, drift and mint, downloads publishing, pane's redeploy, and post-deploy smoke tests against the live URL.
- **Deploy also owns infra plans on MRs.** On `mr-updated` for a change touching `infra/**`, CD dispatches a plan job to that forge's runner, in a protected job that never runs the MR's own CI config, with the read tokens and state read password as today. The result comes back through the gate as `jimhillr/infra-plan`, plus the credential-change flag, and the gate requires it. If state encryption moves into `tofu_state` (secrets plan section 5), the plan needs only a short-lived read token.
- **The interface** is two events the gate signs and sends to the deploy Worker over a service binding (both run on the same Cloudflare account), the same from every forge. The deploy Worker stores each one in a Durable Object before it acknowledges it, so nothing is lost if a step fails:
  - `merged`: `seq`, commit SHA, tree SHA, MR reference, affected projects, check results, and artifact hashes if CI built them;
  - `mr-updated`: head SHA, tree SHA and changed paths, for infra plans.
  Statuses go back through the gate, so deploy never writes to a forge and costs nothing against the write budgets.
  The forge CI thread owns the contract, in `/mnt/project-files/forge/ci-design/events.md`. `seq` is a D1 counter the gate increments in the same transaction that records the landed commit.

  Built differently on 2026-12-28: `merged` is the event hub's `forge.change.landed` ([deploy/service](../../service/README.md#a-landing-arrives)). It has `seq`, the commit, the change's number and the files it changed; the deploy service works out the targets. `mr-updated` waits for [phase 3](../issues/deploy-phase-3-tofu-dispatch.md).

Because nothing on a forge deploys, failover and split brain don't matter to deploys: a mirror's CI has no deploy jobs, and changing the primary changes nothing here. The gate is the only sender of `merged`.

### 5.5 Compute: Cloudflare Free, with a hard cap of $0

| Work | Compute | Hard cap |
| --- | --- | --- |
| Take events, leases, desired vs live, pins | Worker + one SQLite Durable Object per target, on Workers Free | Free limits: 100,000 requests a day. Over the limit, requests fail; nothing is billed. |
| Run a deploy step by step (acquire, upload, check, switch, smoke, complete or roll back) | Cloudflare Workflows, on Workers Free | Same Free limits. Each step has the Free plan's 10 ms of CPU, which is enough for API calls but has to be proven for large Pages uploads in phase 0. |
| Workers and Pages uploads, switches and rollbacks | API calls from the Workflow | — |
| OpenTofu plan and apply, `tofu_state` deploy, Infra Mint | A job CD dispatches to the primary forge's runner (GitHub's `workflow_dispatch` or GitLab's pipeline trigger API). The job takes the CD lease first and reports back. | GitHub's standard runners are free for this public repo. GitLab Free has 400 minutes a month, then jobs stop. Neither has a payment method. |
| Builds | None in CD. It deploys the build the merge checks made on each forge's runner. | — |
| Artifacts | The forge's own CI artifacts (GitHub keeps them 90 days, GitLab 30 by default), fetched by hash | Forge quotas, free |

This follows Jim's split: CI runs on each forge's own runner, and CD is one service for every forge. Only the infra applies, which are rare, borrow a forge runner, and CD still owns their order, lease and record. If OpenTofu's state encryption moves into `tofu_state` (secrets plan section 5), infra plans could later run on any merge-check box, including Flux.

### 5.6 Build once, deploy the same bytes

The merge checks build each deploying target on the forge's runner and record the output's SHA-256 hashes in the check results. The gate copies them into `checks[].artifacts` in the `merged` event and signs the whole message (agreed with the forge CI thread, 2026-11-28). CD fetches the artifact from the forge, by tree SHA, checks every hash against the signed event, and uploads exactly those bytes.

Keying by tree SHA, not commit SHA, matters: the gate's squash fast-forward makes a new commit with the same tree as the MR's head, so the merge-check build matches the landed commit.

No R2 bucket is needed. R2 needs a payment method on the account, so it has no hard cap. Rollback doesn't need stored artifacts either, because Cloudflare keeps the history: Workers keep their recent versions, and Pages keeps every deployment. If a forge has deleted an old artifact by the time it's needed, CD re-runs the merge-check build for that tree on the forge's runner.

Weekly CD stops redeploying blindly. It deploys only if live doesn't match desired (5.9), and Nightly CI still rebuilds everything to catch rot and expired secrets, as Jim wanted.

### 5.7 Infra: OpenTofu under the lease

What stays the same: state in `tofu_state` on D1, encrypted by OpenTofu, with the passphrase never in the Worker; MR plans with `-lock=false` and the read password (now dispatched by CD, 5.4); the saved-plan-then-apply flow and the guard report (IAC-001 to IAC-005).

What changes:

1. **Plan and apply under one lease.** The job takes the `infra` lease for its `seq`, then plans, then applies exactly that saved plan, then completes. OpenTofu refuses a saved plan if the state changed since it was made ("saved plan is stale"), so an apply can never land on state it didn't see. Combined with the lease, this makes infra applies idempotent: a retry re-plans, and an unchanged plan is a no-op.
2. **Tie the state lock to the lease.** The tofu `http` backend sends basic auth, and `tofu_state` currently ignores the user name. We set `TF_HTTP_USERNAME` to the lease's fencing token, and `tofu_state` asks `jimhillr-deploy` (service binding) whether that token holds the `infra` lease before it accepts `LOCK` or `POST`. A stale runner then can't write state at all. This is a small change in `tofu_state/src/backend.rs` and its e2e test.
3. **Stale locks clear themselves.** When an `infra` lease expires, the service calls `UNLOCK` on `tofu_state` with the lock ID it recorded, so nobody has to run `force-unlock` by hand. The lock row stays in the audit log.
4. **Drift checks** stay read-only, with `-lock=false`, and need no lease. They no longer wait behind applies.
5. **Credential level** stays as Jim decided: GitHub-only behind `infra-credentials` until the forge phase 4 OIDC token exchange. Its lease (`infra-credentials`) also needs an approval record from Jim (a tap on pane's approve page), so when it moves to deploy compute, the approval moves with it instead of depending on GitHub environments. That move is its own credential change for Jim under decision 0010.
6. **Bootstrap pieces** (`tofu_state`, the gate, the self-hosted forge on Flux) deploy through CD under the `infra` lease, never from the thing being changed. `jimhillr-deploy` can't deploy itself: its own releases are a manual job on the primary forge that Jim approves, with a break-glass runbook. infra never manages the store its own state lives in, and the same rule applies here.
7. **Jim approves dangerous applies, at token-mint time** (Jim, 2026-11-28 19:33 UTC, secrets plan section 4.7 in MR !20). CD sends the saved plan to secret management. Secret management classifies it itself, with infra guard IAC-001 to IAC-005, and mints a 15-minute apply token tied to that plan's hash. A plan that grants or widens access, deletes or replaces anything, touches end-user protection, or crosses a rollback barrier needs Jim's passkey approval first. Added resources, such as new deploys and new pages, stay automatic. CD only ever applies that exact classified plan, under the same lease, so nothing changes between approval and apply. Until secret management exists (secrets phase 3), the `infra-credentials` environment approval covers it, as today.

### 5.8 Ordering

- **Within a target:** `seq` only goes up (5.3).
- **Across targets:** a target's `acquire` for `seq` N waits while any target in its `depends_on` that commit N changed is below N. So in race 5, the Worker waits for `infra` to apply commit N, then deploys.
- **Breaking changes use expand, then contract**, enforced by the merge checks in 5.12.
- **Migrations are their own step.** A target's database migrations apply under that target's lease, before the code that needs them. The lease service never coalesces across a commit with a migration or a rollback barrier: each one deploys in order, so an auto-rollback only ever goes back one checked step.

### 5.9 Desired versus live, and nightly reconcile

The service keeps, per target, `desired_seq` (the latest landed commit that changed it and passed CI), `live_seq`, `live_version_id`, and `pinned`.

Weekly CD becomes reconcile. It rebuilds every deploying project to catch rot, compares with live, and deploys only where `live_seq < desired_seq` and the target isn't pinned. It's a no-op on a healthy night. The rebuild runs on deploy compute, so it no longer spends any forge's CI minutes (GitLab Free has 400 a month).

pane's health page reads this table instead of GitHub's Deployments list. It's the "what's live where" view for every host.

### 5.10 Rollback

| Kind | How | Who |
| --- | --- | --- |
| **Fast rollback** of an app | Re-point the target to the last good version Cloudflare kept: a Workers rollback to the previous version, or the Pages rollback API to the previous deployment. Takes seconds, with no rebuild. The service records it and **pins** the target at that `seq`. | Automatic when post-deploy smoke tests fail (Jim, 2026-11-28). Jim, any time, from pane or `chores deploy rollback <target>`. |
| **Unpin** | Clears the pin, so the next landed fix deploys normally | Jim only |
| **Infra rollback** | Roll forward: a revert change through the gate, applied normally. Never a hand edit of state. | Agents open the revert MR, Jim approves, the gate lands it |
| **State rollback** (break-glass) | `tofu_state` keeps 10 versions. The D1 query in its README removes the latest. | Jim only, with the runbook, while holding the `infra` lease |
| **Global freeze** | `chores deploy freeze` stops every acquire, for incidents and failovers | Jim, or the monitoring watchdog (decision 0023) when it opens an incident |

Agents can propose a rollback (the `eval-triage` advice in AGENTS.md already does) and open revert changes. Only the smoke-test auto-rollback acts on its own, and it only ever moves a target back to a version that was live before.

### 5.11 Failure modes

| Failure | Result |
| --- | --- |
| `jimhillr-deploy` down | Nothing deploys (fails closed). It runs on the same Cloudflare account as every target, so if Cloudflare is down, deploys fail anyway. Break-glass: Jim rolls back in the Cloudflare dashboard, or runs one manual job on the primary forge with `DEPLOY_BREAK_GLASS=1`. It deploys without a lease, records itself when the service is back, and pins the target until Jim reviews. |
| Gate down | Nothing new lands, so nothing new needs deploying. Rollbacks still work. |
| A Workflow step or tofu job dies mid-deploy | The lease expires, the target is `unknown`, and the next acquire verifies what's live before going on. A Workers version upload that never switched is harmless. |
| A forge goes down, or two forges both think they're primary | No effect on deploys. Only the gate sends `merged`, and no forge runs deploy jobs. |
| A duplicate or late `merged` event | Idempotent: `acquire` answers `superseded` for a `seq` already live. |
| Someone deploys by hand outside the flow | The post-deploy confirm, and the nightly reconcile, see a live version the service didn't record. It flags `conflict` and pages Jim. |

### 5.12 Zero-downtime deploys and rollback safety

Jim, 2026-11-28: "I just approved automated rollbacks which means we need ZDD protections as a part of our deployment. As a part of the deploy domain we should have checks in ci to ensure database migrations, schema changes and whatnot are safe to rollback."

**The rule: N and N-1 must both work with everything either of them wrote.** An auto-rollback puts version N-1 back in front of data that N already wrote, and during a gradual deploy both run at once. So every change must be:

- **backward compatible**: N reads and serves everything N-1 wrote, and accepts requests from N-1's clients (cached Pages assets and the installed Android app keep calling the API after a deploy);
- **forward compatible**: N-1 reads everything N wrote, without failing or losing data;
- **expand, then contract**: anything removed or renamed is removed only in a later change, after no live or rollback version uses it.

**What counts as state.** Today only `tofu_state` has a D1 schema, but D1 is coming for feature flags (decision 0018), feedback (0021), the gate and deploy itself. The checks cover:

| State | Rollback hazard | Kept safe by |
| --- | --- | --- |
| D1 and Durable Object SQLite schemas | N-1 hits a dropped or renamed column, or a new NOT NULL column without a default | Migration lint and the rollback test |
| Durable Object class migrations in `wrangler.toml` (`deleted_classes`, `renamed_classes`) | Deleting a class deletes its data, with no undo | A rollback barrier, Jim's review |
| Stored formats: KV values, R2 objects, Durable Object storage, Queue messages, cookies, `localStorage` | N-1 can't parse what N wrote | A versioned format list and golden fixtures |
| Worker APIs used by cached clients | An old client calls a removed route or field | Contract tests against N-1's client fixtures |
| Infra (OpenTofu) | Replacing or destroying a D1 database, R2 bucket, KV namespace or DO namespace loses data. Rolling back code doesn't bring it back. | A guard rule on the plan, and a rollback barrier |
| Auth0 and other vendor config under IaC | N-1 expects a callback URL, scope or rule that N removed | Same expand-then-contract rule, checked in the infra plan |

**Merge checks** (rules owned by deploy, run by forge CI as required jobs: `mise run //deploy:zdd`, built into the `deploy` CLI):

1. **Migration lint.** Parse every new `migrations/*.sql` with the SQLite dialect of `sqlparser` (Rust), and sort each statement:
   - *expand*, allowed: `CREATE TABLE`, `CREATE INDEX`, `ADD COLUMN` that's nullable or has a default, new triggers and views;
   - *contract*, a rollback barrier: `DROP` of a table, column, index or view, `RENAME`, a table rebuild (SQLite's create, copy, drop, rename), and adding NOT NULL or a check constraint to existing data.
   - A contract migration must be in a change with no code changes, and nothing in main's tip, the change's base, may still reference what it drops (a `grep` of the dropped names across the target's source and its stored fixtures).
2. **Migrations never change once applied.** A migration file on main is immutable (hash list in `deploy/targets.toml`), and new ones only append, in order.
3. **The rollback test.** For every target the change touches that has state, CI runs, on a local D1 and Durable Objects under Miniflare:
   1. build the base (N-1) and the change (N);
   2. apply N-1's migrations, then load N-1's seed fixtures;
   3. apply N's migrations, then run **N-1's** tests against that schema (old code, new schema);
   4. run N's smoke tests, which write data;
   5. run **N-1's** smoke tests again against what N wrote (a rollback after writes).
   It's the same sequence as a real auto-rollback, so a red result means the rollback would break production.
4. **Stored formats.** Each target lists its stored formats in `docs/data-formats.toml` (name, version and where it's stored). Each format keeps golden fixtures for every version still in the rollback window. N must read N-1's fixtures, and N-1 must read N's. A changed format with no version bump, or a dropped reader for the previous version, fails.
5. **Client contract.** Workers that serve an API keep recorded requests from the previous client build (`tests/contract/`). N must answer them the same way. Routes and fields are removed only in a contract change.
6. **Infra guard.** A new IaC rule (next to IAC-001 to IAC-005) fails the plan when it replaces or destroys a stateful resource, unless the change is marked as a contract change. Stateful resources get `prevent_destroy`. The infra plan status (`jimhillr/infra-plan`) carries the result.
7. **Barrier label.** A change with any rollback barrier gets the `rollback-barrier` attention tag (PR-001) and needs Jim's review, whatever paths it touches.

**At deploy time:**

- Each artifact carries `zdd.json`: its migrations, its stored-format versions, and whether it's a rollback barrier.
- Migrations apply under the target's lease, before the code switch. They're never rolled back. Rolling back moves code only, and the expanded schema stays.
- Before a contract migration runs, the deploy records a D1 Time Travel bookmark, so a restore point exists for break-glass. Restoring loses later writes, so it's Jim-only.
- **Auto-rollback never crosses a barrier.** If a deploy after a barrier fails its smoke tests, deploy pins the target, doesn't roll back and pages Jim to fix forward.
- **Gradual deploys for Workers.** The new version takes 10% of traffic for 5 minutes, with smoke tests and the error rate from Workers observability, then 100%. Both versions run at once during that window, which is exactly what the N/N-1 rule protects. Pages switches all at once, so it relies on the checks.
- **Feature flags first** (decision 0018). New behavior ships dark and turns on with a flag, so the fastest rollback is turning the flag off, with no deploy at all.

**Ownership.** Deploy owns the rules, the `deploy zdd` checks and the fixtures format. Forge CI runs them as merge checks. Each product owns its own fixtures and contract tests.

## 6. Credentials

- The Cloudflare **app deploy** token lives only in `jimhillr-deploy`'s Worker secrets. No forge holds it any more, which is the biggest part of case 10's job, and GitLab never needs Cloudflare tokens as a stopgap.
- **Infra tokens stay where they are today**: the primary forge's protected `infra` environment, readable only by the tofu job CD dispatches on main. The credential level stays GitHub-only behind `infra-credentials` until forge phase 4's OIDC token exchange, as Jim decided. In phase 3 of the secrets plan, both come from secret management instead.
- The forge read token CD uses to fetch artifacts and dispatch tofu jobs is read plus pipeline-trigger only, in the deploy Worker's secrets.
- The gate signs its events. The deploy Worker checks the signature, so there's no public lease API to protect.
- Nothing here goes in git or tf state. New names go in `secrets.toml` with their scope.

## 7. Write budgets

Deploys stop writing to forges. Deployment records, environment approvals and deploy statuses all move to `jimhillr-deploy`, which pane reads. That takes about 2 to 3 writes off every deploying push today (GitHub deployment and status records), which matters under 150 writes an hour per host. The only forge write left is the `jimhillr/infra-plan` status, which the gate posts as part of its own budget.

## 8. Conformance cases for deploys

`deploy conformance` runs against a sandbox target (a throwaway Worker and Pages project on the same account, named `jimhillr-deploy-sandbox-*`):

1. Two concurrent deploys of the same target: exactly one switches.
2. An older `seq` after a newer one: refused as `superseded`.
3. An expired lease can't switch (its `check` fails).
4. A dependent target waits for its dependency's `seq`.
5. A pinned target refuses forward deploys until unpinned.
6. A failed smoke test rolls back and pins.
7. A `merged` event without a valid gate signature is refused.
8. A stale runner can't `LOCK` or `POST` to `tofu_state` (5.7 point 2).
9. A runner killed mid-apply leaves no lock once its lease expires.
10. Nightly reconcile is a no-op when live matches desired.
11. A failed smoke test after a rollback barrier pins and pages Jim, and doesn't roll back.
12. A planted unsafe migration (`DROP COLUMN` with code that still reads it) fails the merge checks, and a planted format change with no reader for the previous version fails too.

Like forge's conformance, any red case stops deploys until it's green again.

## 9. Phases

| Phase | What | Touches production? |
| --- | --- | --- |
| 0, now (GitHub suspended) | This design and the domain decision. The lease Durable Object, the Workflow and conformance cases 1 to 7, built and tested under `wrangler dev`. A test that the largest Pages upload fits the Free plan's CPU limit per step. | No |
| 1 | `targets.toml`. A stopgap on the current primary: give `push-main` a per-project `concurrency` group with `cancel-in-progress: false`, which closes the check-then-act race on one host. The gate adds `seq`, tree SHA, artifact hashes and the signed events (forge). The zero-downtime merge checks. | Only through normal approved changes on the current primary |
| 2 | `jimhillr-deploy` deployed on Workers Free with app deploys, after Jim approves it and the move of the app deploy token (decision 0010). Forge stops rendering app deploy jobs. pane reads deploy records. Auto-rollback with pins. | Yes, Jim-approved |
| 3 | tofu jobs dispatched by CD under the lease, the `tofu_state` lease check (case 8), nightly reconcile, gradual Workers deploys | Yes |
| 4 | The credential level and Infra Mint leave GitHub, with the forge OIDC token exchange | Yes, Jim-approved credential change |

## 10. Cost at scale

Hard cap: **$0**. No payment method is added anywhere. Over a free limit, the work fails and pages Jim instead of billing.

| Scale | Money a month | Tightest free limit | Claude effort |
| --- | --- | --- | --- |
| Now (27 projects, about 10 deploys a day) | $0 | None close. Under 2,000 Worker and Durable Object requests a day, out of 100,000. A few infra runs a week. | About 2 to 3 weeks of thread work through phase 3 |
| 5x (135 projects, about 50 to 150 deploys a day) | $0 | Still under 10% of the Free request limit. tofu minutes are free on GitHub. If GitLab is primary, its 400 minutes a month cover about 100 infra runs. | Small upkeep |
| 100x (2,700 projects, thousands of deploys a day) | $0 while under the Free limits, then a choice for Jim | Workers Free's 100,000 requests a day and the Workflows step limits would bind. Moving to Workers Paid ($5 a month plus usage) has no spend cap, so it needs Jim's decision and a cap we can enforce first. | A capacity review when usage passes 50% |

## 11. Downsides

- **A new critical service.** If `jimhillr-deploy` has a bug, deploys stop. That's safe but disruptive, so it needs the break-glass runbook and its own conformance before phase 2.
- **It controls production order.** A bug that wrongly says `superseded` would silently skip deploys. The nightly reconcile and pane's desired-versus-live view surface that within a day.
- **Pages promote semantics.** The upload-then-promote split for Pages relies on the rollback API accepting a preview deployment. That needs testing in phase 0 against the sandbox. If it doesn't work, Pages targets fall back to "check, then upload to production" with a smaller race window, and move to Workers static assets over time.
- **The rollback test costs CI time.** It runs only for changes that touch a target with state, migrations or stored formats, so most changes skip it. Today that's only `tofu_state`.
- **The checks only catch what fixtures cover.** A format nobody lists in `data-formats.toml` isn't checked. The audit fails a target that writes to KV, R2, D1 or Durable Objects with no format list.
- **The Free plan's CPU limit.** Each Workflow step gets 10 ms of CPU on the Free plan. API calls are mostly waiting, which doesn't count, but a large Pages upload has to be proven in phase 0. The fallback is to dispatch app deploys to the forge runner too, as with tofu, while CD keeps the lease and the order.
- **Infra still borrows a forge.** If the primary forge is down, infra applies wait, and app deploys and rollbacks still work. That's the cost of a $0 hard cap.
- **More moving parts during the GitHub suspension.** None of this should run before GitHub or GitLab level 3 is back. Phase 0 is patches only.
