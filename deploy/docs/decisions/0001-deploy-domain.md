# 0001. A deploy domain that owns everything after merge

- Status: Accepted (Jim, 2026-11-28, on decision cards: "Yes, new deploy domain" 18:54 UTC, "Auto-rollback, then pin" 18:55 UTC, zero-downtime point 11 "Yes, keep it as is" 19:02 UTC. Compute: "run our ci on each forge's runner, but we need to centralize the cd" 19:19 UTC and "go forward with the design as is" 19:23 UTC, under a hard cost cap. That replaces his 18:55 UTC choice of Cloudflare Containers, which he later found too costly without an enforceable cap.)
- Date: 2026-11-28
- Deciders: Jim
- Number: project-local, like forge/docs/decisions
- Design: [multi-forge deploys plan](../plans/2026-11-multi-forge-deploys.md)

## Context

Forge decision 0001 makes every git host a dumb pipe, with the gate as the only writer of main and main pushed to every host. Today "a push to main" triggers deploys, and the only thing that serializes infra is GitHub's `infra` concurrency group. With three hosts, that would mean triple deploys, concurrent applies, and old commits overwriting new ones. We already have single-host races too: `deploy-check.sh` checks and then deploys non-atomically, nightly CD can race a push, hand rollbacks get rolled forward, and `tofu_state` locks never expire.

Jim, 2026-11-28: "Currently we use forge runners as a solution for many things but each domain should decide its own compute solution."

## Decision

1. **New project `deploy`**, tier `software-development-platform`, mission: "Put exactly the right version of every jimhillr service live, one change at a time, and make every change easy to undo." It owns push-main deploys, nightly CD, infra plan, apply, drift and mint, `tofu_state` deploys, download publishing, pane's redeploy, post-deploy smoke tests and rollback.
2. **Boundary with forge: CI on each forge's runner, CD centralized.** Forge CI owns the merge checks, on each forge's own runner. Deploy (CD) owns everything after merge, plus infra plans on MRs. The interface is two events the gate signs and sends to the deploy Worker over a service binding: `merged` (gate `seq`, commit SHA, tree SHA, affected projects, check results with artifact hashes, `rollback_barrier`) and `mr-updated` (for infra plans). Statuses go back through the gate. Deploy never writes to a forge directly.
3. **Order comes from the gate's `seq`**, a number that goes up by one for every commit the gate lands on any host. A target never moves to a lower `seq` except by a recorded rollback.
4. **Leases.** `jimhillr-deploy` is a Cloudflare Worker with one Durable Object per target. It grants 15-minute leases with fencing tokens, coalesces superseded commits, waits for dependencies (infra before the apps that use it), and checks the token again right before the step that makes a version live.
5. **Compute: Cloudflare Free, with a hard cap of $0.** Durable Objects and Workflows on Workers Free run leases, ordering and app deploys as Cloudflare API calls. OpenTofu needs a binary, so CD dispatches each infra run as a job to the primary forge's free runner, under the lease. No payment method is added, so a limit fails instead of billing. Never Azure or AWS, and no infra tokens on Flux.
6. **OpenTofu.** State and its lock stay in `tofu_state`. Plan and apply run under one `infra` lease, and `tofu_state` accepts `LOCK` and `POST` only from the current lease holder (fencing token as the basic-auth user name). An expired lease releases its state lock. CD applies only the exact saved plan the secrets broker classified. A plan that widens access, deletes or replaces anything, touches end-user protection or crosses a rollback barrier needs Jim's approval before the broker mints its apply token (Jim, 2026-11-28 19:33 UTC).
7. **Artifacts.** CD deploys the merge checks' own build, fetched from the forge by tree SHA and checked against the hashes in the gate-signed event. Rollback uses the history Cloudflare already keeps (Workers versions, Pages deployments). No R2 bucket, because R2 needs a payment method.
8. **Rollback** re-points a target to a stored artifact and pins it. A deploy that fails its post-deploy smoke tests rolls back automatically, pins and pages Jim (Jim, 2026-11-28). Only Jim unpins. Infra rolls forward with a revert through the gate. State rollback is break-glass and Jim-only.
9. **Credentials.** The app deploy token moves from forge secrets into the deploy Worker's secrets, as a credential change Jim approves (decision 0010). Infra tokens stay in the primary forge's protected `infra` environment, readable only by the jobs CD dispatches. Nothing goes in git or tf state. The credential tier stays GitHub-only until the forge phase 4 broker, as Jim decided.
10. **Interim rule.** Until `jimhillr-deploy` is live, only one host deploys: GitHub when it's back, as today. GitLab unblock level 3 (forge decision 0001) is met by the gate sending `merged` events to this service, not by copying Cloudflare tokens to GitLab.
11. **Zero-downtime and rollback safety** (Jim, 2026-11-28). Every change keeps versions N and N-1 working with everything either wrote: expand, then contract. Deploy owns merge checks that forge CI runs: migration lint, immutable migrations, a rollback test (N-1's tests against N's schema and data), golden fixtures for stored formats, client contract tests, and an infra guard against replacing stateful resources. Contract changes are rollback barriers: Jim reviews them, and auto-rollback never crosses one. Workers deploy gradually (10% for 5 minutes). See plan section 5.12.
12. **Conformance.** `deploy conformance` runs the 12 cases in the design against sandbox targets. Any red case stops deploys.

## Amendment (2026-12-28): each deploy runs on its target's Durable Object

Point 5 has a Cloudflare Workflow run each deploy. A Workflow is a JavaScript class, and `workers-rs`, the crate our Workers use, can't define one (checked in 0.9.0 and 0.10.0, December 2026), while all code here is Rust. So the target's own Durable Object runs its deploy from its alarm, one saved step at a time ([deploy/service](../../service/README.md)).

It keeps what the Workflow was for: a step survives a restart and is tried again. The lease and the deploy are also saved together, so they can't disagree. It stays the same vendor and adds no cost. What we give up is Cloudflare's dashboard view of each run; the target keeps its last 20 deploys instead. Look at it again if `workers-rs` gains Workflows.

## Amendment (2026-12-28): landings come through the event hub

Point 2 has the gate send `merged` to the deploy Worker itself. The gate now tells [the event hub](../../../operate/events/README.md) of every landing (operate decision [0004](../../../operate/docs/decisions/0004-event-hub.md)), so the deploy service listens there: `forge.change.landed` carries `seq` and the files the landing changed. The gate says what changed, and the deploy service, which knows how targets are built, says which targets that means. The hub signs, keeps and resends each delivery, so the gate needs no second sender. `mr-updated` comes with infra plans in [phase 3](../issues/deploy-phase-3-tofu-dispatch.md).

## Amendment (2026-12-30, Accepted by Jim, 2026-12-31 02:33 UTC): the bundle is built once, after landing

Point 7 has CD deploy the merge checks' own build. Measured on 2026-12-30 ([what a deploy spends its minutes on](../../../forge/docs/research/2026-12-deploy-builds.md)), the checks build no release bundle today, a deploying project is checked 1.52 times per pull request, and 36% of deploys land on files no accepted check covers. Building in the checks would cost about 1.9 times the compile minutes and still need a build after landing.

So a job on `main` that holds no secret builds the bundle once, and a second job that runs no project code hands it to the deploy Worker. Nothing a pull request built goes live. The deploy Worker checks where it came from, keeps it for 3 days in a private R2 bucket only it can reach, and uploads it under its lease. This replaces "No R2 bucket": the account has had R2 since December 2026, inside its Cloudflare budget. What we give up is about 4 minutes of waiting on the deploys whose checks would have matched.

| | Now | 5x | 100x |
| --- | --- | --- | --- |
| Compile, on GitHub while public | $0 | $0 | $0 |
| Compile, on Containers later | $54 a month | $270 | $5,400 |
| Bundles in R2 | $0 to $1 a month | $0 to $5 | $0 to $100 |

## Alternatives considered

- **Fold deploys into forge.** Rejected. Forge would then hold production credentials and rollback authority, and it's meant to be a dumb pipe.
- **Fold deploys into infra.** Rejected. infra is the IaC definitions. App deploys, ordering and rollback aren't IaC, and infra must not manage the services that run it.
- **Every deploy on the deployer forge's CI (option B).** The fallback if the Free plan's 10 ms of CPU per step blocks large API uploads. It keeps the app deploy token on a forge.
- **Cloudflare Containers or a fixed-price VPS for tofu.** Rejected: Containers need Workers Paid, which has no spend cap and lifts the free hard limits on every Worker. A VPS is a new vendor holding infra tokens.
- **Each host's native environments, Argo CD or Flux CD, Terraform Cloud or Spacelift.** Rejected. See the design, section 4.

## Cost at scale

| Scale | Cost |
| --- | --- |
| Now (27 projects) | $0, with a hard cap: Free plan limits fail instead of billing |
| 5x (135 projects) | $0. Under 10% of the Free request limit. |
| 100x (2,700 projects) | $0 until the Free limits bind. Then Workers Paid needs Jim's decision and a cap we can enforce. |


## Downsides

- A new critical service. A bug stops deploys (fails closed), so it needs a break-glass runbook and its own conformance before it holds production tokens.
- It holds the Cloudflare deploy token, so decision 0010's credential rules apply to it.
- The Free plan's 10 ms of CPU per step is unproven for large Pages uploads until phase 0 tests it.
- Infra applies wait if the primary forge is down. App deploys and rollbacks don't.
