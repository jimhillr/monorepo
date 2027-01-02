# deploy/service

The deploy service of [decision 0001](../docs/decisions/0001-deploy-domain.md):
it puts one version at a time live on each target, in the order commits
landed on `main`, and puts the last good version back when a new one fails
its smoke test.

**Live for one thing.** On `deploy.jimhillr.com` it keeps the bundles Push
Main builds ([below](#a-bundle-is-handed-over)). It deploys nothing yet: it
has no deploy token, no signing secret for the event hub and no target map.
The rest runs only under `wrangler dev`, against a stand-in for Cloudflare's
API. Turning it on is [phase 2](../docs/issues/deploy-phase-2-service-live.md)
and needs Jim's approval.

```mermaid
flowchart LR
  accTitle: How a landed commit goes live
  accDescr: The gate tells the event hub of each landing. The hub sends it, signed, to the deploy service Worker, which saves it on the Durable Object of each target the landing changed. That object takes its own lease, uploads the version, makes it live, reads it back and runs the smoke test, and goes back to the last good version when the test fails.
  gate["Gate"] -- "landed, seq 43" --> hub["Event hub"]
  hub -- "signed delivery" --> worker["Worker"]
  worker -- "want seq 43" --> target["Target<br/>one Durable Object each"]
  target -- "live seq?" --> dep["Targets it needs"]
  target -- "read, upload, switch, smoke test" --> cloud["Cloudflare's API<br/>(a stand-in in phase 0)"]
```

## A bundle is handed over

Push Main builds what a deploy uploads once, in a job that holds no secret.
A second job, which runs no project code, sends it here:
`PUT /bundles/<commit>/<project>`, a `.tar.gz` with its SHA-256 in
`X-Bundle-Sha256` ([src/bundle.rs](src/bundle.rs), [src/keep.rs](src/keep.rs)).

1. The job's identity token, signed by GitHub, is checked before the body is
   read ([forge/oidc](../../forge/oidc/README.md)). It must be for this
   service, from `push-main.yml` as `main` has it, for a push to `main` that
   put exactly this commit there. No key exists to mint or leak.
2. The body streams into a private R2 bucket that only this Worker is bound
   to, as `<project>/<commit>.tar.gz`. The bucket refuses bytes that don't
   match the hash.
3. The answer is 201, or 200 with the first one's hash when the commit already
   has a bundle: it is never replaced.

A bundle can be 95 MB, a little under what Cloudflare lets one request carry,
and is deleted after 30 days for now, 3 later
([to-do](../../forge/issues/deploys-2-keep-the-checked-bundle.md)). Nothing reads one back yet
([to-do](../../forge/issues/deploys-4-first-target-from-our-runner.md)).

## A landing arrives

The [event hub](../../operate/events/README.md) posts its signed deliveries
to `POST /events` ([src/landed.rs](src/landed.rs)). The subscription is
[deploy/subscriptions/deploy-service.toml](../subscriptions/deploy-service.toml),
off until phase 2.

1. The signature is checked against `DEPLOY_WEBHOOK_SECRET` before anything
   in the body is read.
2. Each `forge.change.landed` event has a `seq` that goes up with every
   landing, and the files it changed. The target map
   ([src/targets.rs](src/targets.rs), the `TARGET_MAP` var) says which files
   each target is built from. A landing whose files the gate couldn't read
   counts for every target.
3. Every target it touches saves the landing before the service answers 202.
   With any other answer the hub sends it again.

A repeat, or a landing older than one a target has, changes nothing.

## The lease

One Durable Object per target handles one call at a time, so checking and
taking the lease is one step ([src/target.rs](src/target.rs)).

| Call | What it does |
| --- | --- |
| `want` | Asks for a commit to go live. Only the newest stays, so commits that land together deploy once, and it keeps what the older ones needed. |
| `acquire` | Gives a 15-minute lease and a **fencing token**, a number that goes up with every lease. Or answers `superseded` (this commit or a newer one is live), `held`, `wait` (a target it needs isn't there yet) or `pinned`. |
| `renew` | Gives the lease its full time again. |
| `check` | Call it right before the switch, with the version. A token that isn't current gets `stale`: don't switch. |
| `complete` | Records how it ended. It takes "live" only for a version `check` cleared. |
| `pin`, `unpin` | Holds a target where it is, and lets it go again. |

A lease that runs out leaves the target **unknown**: the next holder is told
to read what is live first, and nothing older than a version that may be
live is let through.

## A deploy

The target's own deploy ([src/run.rs](src/run.rs)) reads what is live,
uploads, switches, reads back, and runs the smoke test. Each step is saved
before it happens, so a Worker that stops goes on from there. A test stops
it at every step and checks that what is live is what the record says.

| What happens | How it ends |
| --- | --- |
| The upload fails three times, or the switch never takes | `failed`: nothing changed, and the next commit goes as usual |
| The smoke test fails three times | `rolled_back`: the last good version is live again, and the target is pinned |
| A version this service didn't put there is live, or the rollback fails | `broken`: the target is pinned and changes nothing more |

## Not built yet

- The real target map: only the test has one
  ([phase 1](../docs/issues/deploy-phase-1-targets.md)).
- Plans for an open pull request that changes infra
  ([phase 3](../docs/issues/deploy-phase-3-tofu-dispatch.md)).
- Uploading a kept bundle, Cloudflare's API, the deploy token, paging Jim, and who may unpin
  ([phase 2](../docs/issues/deploy-phase-2-service-live.md)).
- Stopping at a rollback barrier: today it always goes back, and always
  skips to the newest commit
  ([phase 3](../docs/issues/deploy-phase-3-gradual-and-barriers.md)).

## Test it

```bash
cd deploy/service
cargo test            # the rules, natively
mise run conformance  # cases 1 to 8 under wrangler dev, about 40 seconds
```

The [cases](../docs/plans/2026-11-multi-forge-deploys.md#8-conformance-cases-for-deploys)
are in [tests/conformance.rs](tests/conformance.rs). Case 8 is a
bundle's hand-over, with a stand-in for GitHub's keys.
