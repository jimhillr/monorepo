# 0004. Deploy, deliver, distribute: one CD plan where the D has three meanings

- Status: Accepted (Jim approved PR [#2093](https://github.com/jimhillr/monorepo/pull/2093), 2026-12-24 06:48 UTC: "I think the plan is a great first start which we can evolve over time")
- Date: 2026-12-24
- Deciders: Jim
- Asked by: Jim, 2026-12-24 05:55 UTC: "We should ask Fable to design us
  a canary/blue/green deploy/rollout strategy. I always think about it
  this way. There is deploy, deliver and distribute. So deploy is the
  step that gets code into a real environment (for us p1 or p2). Then
  deliver is opening it up for traffic somehow (routing, rollout,
  etc..). Distribute is how different user cohorts see new
  functionality. So distribute is rolling out features or feature flags,
  A/B tests etc.. Currently we don't have a way to deploy without
  delivering or distributing. We have no way to do a proper delivery
  (rollout, canary, etc..). We have some primitive distribution with
  primitive feature flagging, but we should formalize that as a part of
  a fully designed CD plan where the D has three meanings."
- Builds on: [decision 0001](0001-deploy-domain.md) (the deploy domain,
  leases, rollback and pins, the zero-downtime rule),
  [decision 0003](0003-keep-wrangler.md) (Wrangler stays),
  [standards decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  and [auth_sdk decision 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
  (per-user flags), the lifecycle codes in
  [name-mutability.md](../../../standards/docs/name-mutability.md#lifecycles)
  (`p1`, `p2`)
- Amended by: [decision 0005](0005-safe-to-deliver.md) (proposed): items 6, 8, 9, 11 and 12
- To-dos: epic "Deploy, deliver, distribute" in [deploy/issues](../../issues/)
  and [auth_sdk/issues](../../../auth_sdk/issues/)

## Context

Today the three Ds are one step. A landing on `main` runs `mise run
deploy`, which is `wrangler deploy` (or `wrangler pages deploy`): the new
build is uploaded and takes all traffic in the same call. Nothing we
ship can sit in production without serving customers, and nothing can
serve some customers before it serves all of them.

What exists, and what is missing:

| | Have | Missing |
| --- | --- | --- |
| **Deploy** | 28 Workers and 7 Pages sites deploy from `main` only, each answering `/version.json`. | A way to put a build in production that takes no customer traffic, and to check it there. |
| **Deliver** | Nothing. Decision 0001 plans "10% for 5 minutes" for Workers ([to-do](../issues/deploy-phase-3-gradual-and-barriers.md)), unbuilt. | Canary, blue/green, a hold, checks between steps, a rollback that is a traffic change and not a rebuild. |
| **Distribute** | Per-user flags in each app (off, on, chosen people), personas, a history of every change; edge flags on the sites; one hand-built A/B test in Bear Down. | Stages between "chosen people" and "everyone", cohorts, a standard experiment, kill switches, and a rule that retires flags. |

Cloudflare already gives Workers the pieces delivery needs (checked
2026-12-24; `developers.cloudflare.com` is blocked from agent sessions,
so these come from search results of its pages and the first to-do
proves each one on a real Worker):

- `wrangler versions upload` makes a **version** that is in production
  but in no deployment: it serves nothing until a later
  `wrangler versions deploy`
  ([versions and deployments](https://developers.cloudflare.com/workers/versions-and-deployments/deployment-management/)).
- A version has its own **Version URL** on `workers.dev`, and runs with
  the Worker's production bindings
  ([Version URLs](https://developers.cloudflare.com/workers/versions-and-deployments/version-urls/)).
- A deployment holds one or two versions with a percentage each
  (`wrangler versions deploy <id>@10% <id>@90% -y`), using any of the
  last 100 versions
  ([gradual deployments](https://developers.cloudflare.com/workers/versions-and-deployments/gradual-deployments/)).
- A request with the `Cloudflare-Workers-Version-Overrides` header
  reaches a named version on the real host, if that version is in the
  current deployment, even at 0%
  ([version overrides](https://developers.cloudflare.com/workers/versions-and-deployments/version-overrides/)).
- `Cloudflare-Workers-Version-Key` keeps one caller on one version
  through a rollout
  ([version affinity](https://developers.cloudflare.com/workers/versions-and-deployments/gradual-deployments/version-affinity/)).
- Limits: a Durable Object runs one version at a time, script-level
  settings (cron triggers, routes) apply to every version at once, a
  Container has its own rollout steps
  ([Container rollouts](https://developers.cloudflare.com/containers/platform-details/rollouts/)),
  and Pages has no split at all.

## Decision

Each item is a default, so Jim can answer "yes to all".

### The three Ds

1. **Three steps, three questions, three records.** Every change moves
   through them in order, and each can stop without the others:

   | Step | Question it answers | Unit | Who moves it | Undo |
   | --- | --- | --- | --- | --- |
   | **Deploy** | Is this build in production and healthy there? | a version of a target | CD, on every landing | Nothing to undo: it serves nobody |
   | **Deliver** | How much customer traffic does the version take? | a share of requests, 0 to 100% | CD by the target's policy, or Jim when held | Shift the share back, in seconds |
   | **Distribute** | Which people see the new behavior? | a flag's stage | The app's manager on its Flags page, never git | Move the flag back a stage, in seconds |

   Deploy and deliver move **code**; they belong to the deploy domain.
   Distribute moves **behavior** inside code that is already at 100%;
   the flags library in `auth_sdk` owns it and each product runs it.
   "Release" is not a fourth step: a feature is released when its flag
   reaches `everyone`.

2. **`p1` and `p2` are lanes of production, not two copies of it.**
   `p1` is the version most customers get. `p2` is the candidate: a
   version deployed beside `p1` in the same Worker, on the same
   production data, serving 0% until delivery starts. A canary that
   serves real customers has to read their data, so `p2` shares `p1`'s
   database, buckets and secrets; the zero-downtime rule (decision 0001
   point 11: versions N and N-1 both work with everything either wrote)
   is what makes that safe. A resource gets a `p2` resource ID only when
   the thing being tried is the resource itself (a new database, a new
   store), designed case by case. Whether a change is safe to share
   that data is settled before it gets there: by merge checks for most
   changes, and by `s1` for the risky few (items 21 to 26).

### Deploy

3. **Deploy uploads and verifies; it never shifts traffic.** The shared
   deploy tasks split in two. `deploy` applies expand-only migrations,
   uploads the version, places it in the deployment at 0%, and runs the
   target's smoke checks against it on the real host through a version
   override (and on its Version URL). `deliver` is a separate task. The
   `/version.json` check moves here and reads the candidate through the
   override, since during a split the plain URL answers from either
   version.
4. **A failed deploy check costs customers nothing.** The candidate is
   dropped from the deployment, the landing is marked failed, and `p1`
   never changed. No rollback is needed, and no pin.
5. **Remove waits for add to be fully delivered and distributed.** A
   migration that drops or renames (a rollback barrier in decision
   0001) runs only once the gate of item 30 passes.

### Deliver

6. **Each target names its delivery policy in its own project**, in
   `<project>/docs/delivery.toml`, checked by `chores delivery` (DLV
   rules). A policy is a strategy, steps, a bake time and the checks
   between steps:

   ```toml
   # bear_down/live/docs/delivery.toml
   strategy = "canary"          # canary | switch | hold
   steps = [10, 50, 100]        # percent of requests on the candidate
   bake_minutes = 5             # at each step before the next
   min_requests = 200           # below this, the error-rate check is skipped
   checks = ["smoke", "status", "error-rate"]
   ```

7. **Three strategies.**
   - **`switch`** is blue/green: the candidate is verified at 0%, takes
     100% in one step, and the old version stays in the deployment at 0%
     as the instant way back.
   - **`canary`** steps the share up, baking at each step.
   - **`hold`** deploys and stops. The candidate sits at 0%, reachable
     only by override, until Jim delivers it from pane. This is "deploy
     without delivering". A single change can ask for it too, with a
     `hold-delivery` attention tag on its PR.
8. **Defaults by kind of target**, so a project with no file still gets
   a sane policy:

   | Target | Default | Why |
   | --- | --- | --- |
   | Product API Worker | `canary`, 10% then 50% then 100%, 5 minutes each | Each request stands alone, and the N and N-1 rule covers mixed versions |
   | App or site (Worker with static assets) | `switch` | A page and its hashed files must come from one version; canary waits for the affinity spike (item 11) |
   | Dev-plane and shared-plane Workers | `switch` | Too little traffic for a percentage to say anything |
   | Worker whose change migrates a Durable Object class, or changes cron triggers or routes | `switch`, with the `rollback-barrier` rules of decision 0001 | Cloudflare applies these to every version at once |
   | Container behind a Worker | Cloudflare's own rollout steps, 10% then 100% | Its rollout is separate from the Worker's |
   | Pages site | `switch` only: upload as a preview, promote | Pages can't split; each moves to Workers static assets under its existing to-do |

9. **Checks between steps, honest about small traffic.** A step passes
   when: the smoke evals pass against the candidate (by override); its
   status endpoints are green (decision 0002); and, only when both
   versions served at least `min_requests` in the bake, the candidate's
   error rate is not worse than `p1`'s. Our products have little
   traffic today, so the synthetic checks carry the weight and the
   error-rate check adds to them as traffic grows. A policy never claims
   a signal it doesn't have.
10. **A failed step shifts traffic back and pins.** The share returns to
    the previous version (a deployment change, no rebuild), the target
    is pinned and Jim is paged, exactly as decision 0001 point 8 says
    for rollback. Auto-rollback still never crosses a rollback barrier.
11. **Delivery never needs to know who someone is.** Requests are split
    at random. Keeping one browser on one version (so a page and its
    files match) needs a stable key per visitor, which could mean a new
    cookie; that is a risk review question, and Blue Eel's learners have
    no accounts. So apps use `switch` until a spike, with the risk
    reviewer, picks a key that adds no tracking, or shows none is
    needed. Choosing which **people** get something is distribute's job,
    never deliver's.
12. **One controller per target, on the deploy service.** The stepping,
    baking and checking is a small state machine. It runs in the
    per-target Durable Object decision 0001 already plans (leases, one
    change at a time), on alarms, not in a forge job that would sit
    waiting on a runner and not in an agent. Until that service is live,
    Push Main runs `deploy` then `deliver` back to back with `switch`
    and `hold` only; `canary` arrives with the controller.

### Distribute

13. **Every user-visible change ships behind a release flag that
    defaults to off.** So deploy and deliver carry dark code, and
    turning a feature on is never a deploy. This makes "feature flags
    first" (decision 0001, plan section 5.12) a rule. Bug fixes,
    refactors and changes nobody can see need no flag.
14. **A flag moves through stages**, each change made on the app's
    Flags page and written to its history:

    | Stage | Who sees it | Today |
    | --- | --- | --- |
    | `off` | Nobody | Built |
    | `people` | Named people: Jim, testers, a persona | Built (`some`) |
    | `cohort` | A group the app defines: a level (experts, guardians, educators), or people who opted in to early features | New |
    | `percent` | A share of signed-in people, picked by a hash of the flag and the person, so it is stable and needs no stored list | New |
    | `everyone` | Everybody | Built (`on`) |

    A flag may skip stages. `people_only` keeps its meaning: the flag
    can't pass `people` until the named condition holds.
15. **Four kinds of flag, declared in `authz/flags.toml`:**
    - **release**: temporary. Has a `remove_by` date; once at
      `everyone` for two weeks, its to-do is to delete the flag and the
      old code. The audit fails a release flag past its date.
    - **experiment**: temporary, an A/B test (item 16).
    - **kill switch**: permanent, on by default, there to turn a costly
      or risky part off fast (live scores, sponsor checkout).
    - **mode**: permanent, a choice per person (standards decision
      0018's original sense).

    A flag is never a permission (0018 item 7 stands).
16. **An experiment is a flag with arms, one metric and an end date.**
    People are assigned to an arm by the same hash as `percent`.
    Recording who saw which arm is measurement, so it happens only for
    people who consented, as Bear Down's does today. Blue Eel runs no
    experiments (it is analytics-free). An experiment ends by its date
    with a decision written down: ship an arm, or drop it. Bear Down's
    A/B test moves onto this shape.
17. **Signed-out visitors get `off` or `everyone`.** Stages in between
    need to know who someone is. The sites' edge flags keep working as
    they do (auth_sdk decision 0007).

### Across all three

18. **The cheapest undo goes first.** When something is wrong: move the
    flag back (distribute), else shift traffic back (deliver), else
    land a revert (a new deploy). The incident playbook says so.
19. **One page shows all three.** Pane's "what's live where" (decision
    0001, plan section 5.9) gains, per target: the versions deployed,
    the share each takes and the step it is on, and per product each
    flag's stage and age. Every transition (deployed, step passed,
    delivered, shifted back, flag stage changed) is an event on the
    event hub.
20. **Seats.** Delivery sits behind one small port (upload a version,
    set shares, read a version's health). Cloudflare Workers versions is
    the seat in use. A second hosting vendor's weights and, self-hosted
    on Flux, Gateway API traffic weights are the other seats, designed
    when a second host exists; `delivery.toml` uses only vendor-neutral
    words so a policy survives the move. Distribution's seats are the
    ones standards decision 0018 lists.

### Before deploy: `s1`, only when the risk earns it

Jim, 2026-12-24 06:28 UTC, on item 2: "This is the realm of the s1
environment. It is the environment that is prod-like for testing data
integrity and migrations and whatnot. We should be confident that
anything that goes into p1 or p2 has been tested thoroughly enough with
unit tests, formal verification, fuzzing, and database testing that it
is safe to go there. However, I don't want our s1 environment to be this
giant bottleneck where a large pile of tests have to run. It should be
reserved only for situations in which data integrity, privacy or
security has a high enough risk that we need to run additional tests
before deploy to p2."

21. **Most changes never see `s1`.** What makes a version safe to sit
    beside `p1` on live data is proven before it lands, on a runner
    (`l`): unit tests, fuzzing, Kani proofs on risk-critical code, and
    the database checks of decision 0001 (migration lint, the rollback
    test of N-1 against N's schema and data on a local D1). Those are
    merge checks. `s1` adds to them; it never repeats them.
22. **A change earns `s1` from what it touches, worked out by the
    machine.** `chores delivery` reads the landing's diff and sets the
    `s1` attention tag when any of these is true, so nobody has to
    remember to ask:

    | The change | Why a runner can't settle it |
    | --- | --- |
    | Has a contract migration, or any other rollback barrier | Dropping or rewriting can't be undone; it has to be rehearsed on data of production's size and shape |
    | Migrates a table that holds personal data (named in the product's `docs/privacy.toml`), or rewrites existing rows | A wrong backfill is a privacy or integrity loss |
    | Changes a stored format, or how data at rest is encrypted or keyed | Old and new code must both read real-sized stores written by the other |
    | Changes deletion, retention or export code (the PRIV rules) | "Delete my account" has to finish, and erase everything, on the new shape |
    | Changes how tenants' or people's data is kept apart in the database (the access tables, tenant scoping) | A leak between people only shows with many people's rows present |
    | Replaces or moves a stateful resource in an infra plan | The move itself is the hazard |

    A reviewer or Jim can add the tag by hand. Nothing else goes to
    `s1`: not an expand-only migration on a table without personal
    data, not code with no stored state, not UI.
23. **`s1` rehearses the risky roll-forwards and roll-backs**, and only
    what can't be proven earlier, on the real database engine and never
    a simulator: apply the migration to generated data of production's
    size, and time it; take it down and up again (item 28); run N-1 and N
    side by side on that database, as `p1` and `p2` will; shift back to
    N-1 after N has written, and check N-1 still works; check the
    product's data invariants before and after (row counts, keys that
    must match, nothing readable across people); for a remove,
    bring the data back from its kept copy and from the bookmark taken
    before it (items 31 and 32). Each product
    with state declares its invariants and its data generator once.
24. **`s1` never holds customer data.** Its data is generated: the
    schema comes from the migrations, the row counts from production's
    counts (numbers only, never content), the values from a seeded
    generator. It has no host a customer is given and takes no customer
    traffic (NAM-211). So `s1` needs no production secrets and no
    privacy review of its own.
25. **`s1` can't become a queue.** It runs after the landing and before
    that target's deploy, for that target only; every other target
    deploys as usual. One run per target at a time, and a newer landing
    replaces a waiting one. A run has 15 minutes: over that it fails,
    and the fix is a faster check, never a longer wait. A failed run
    blocks that target's deploy and pages Jim, as a failed deploy check
    does. Pane shows how many landings earned `s1` and how long each
    took; if more than about one landing in ten earns it, the table in
    item 22 is too wide and gets reviewed.
26. **`s1` resources exist per product with state, made by IaC.** Each
    gets one staging Worker and one staging database with `s1` resource
    IDs, reset from the generator at the start of every run. None exist
    today: every resource in the repo is `p1`, and the only `s` IDs are
    in tests of the naming check.

### Zero downtime: roll forward, roll back, and the gate between add and remove

Jim, 2026-12-24 06:31 UTC: "We should have standards around ZDD (zero
downtime deployment) and rollbacks. Our migration system should also
include rollbacks so we could roll-forward and roll-back as far as we
need. The main goal of s1 is to test these critical roll-forwards and
roll-backs. In ZDD typically you add fields then remove the old ones in
two separate deploys. We should have some kind of gate that ensures the
first part of the deploy is complete and fully delivered/distributed
before allowing the second part."

27. **Zero downtime is a standard with rule IDs**, in
    [zero-downtime.md](../zero-downtime.md) (ZDD rules), owned by
    deploy. It turns section 5.12 of the
    [deploys plan](../plans/2026-11-multi-forge-deploys.md) into rules
    with an enforcer each, and adds items 28 to 32. The migration lint
    (ZDD-001 to ZDD-003) is a must before the first split of traffic,
    since from then on two versions share one database on every
    landing.
28. **Every migration has a way forward and a way back.** A migration
    is a pair, `NNNN_<name>.up.sql` and `NNNN_<name>.down.sql`, applied
    by our own small runner in `product_db` (Wrangler's runner only
    goes forward), which records each step in the database. Merge
    checks prove, on a local database, that up then down leaves the
    schema as it was and that up, down, up works. This replaces
    "migrations are never rolled back" in the deploys plan: shifting
    traffic back still moves code only, because N-1 runs on N's
    expanded schema, and the down migration is for going back further
    or clearing an expand that was abandoned.
29. **A change is add or remove, never both.** An **add** (expand)
    migration only adds: tables, nullable or defaulted columns,
    indexes. A **remove** (contract) migration drops or renames what
    old code used, and lands in a change with no code in it. One change
    can't hold both, and the lint says which each is.
30. **The gate between add and remove reads the systems, not a
    person.** Each remove names the add it finishes (`finishes =
    "NNNN"`) and, when the new shape was turned on by a flag, that
    flag. It is allowed only when all of these are true, read from the
    deploy records and the product's flag history:
    - a version that includes the add, and no older one, has taken 100%
      of the target's traffic for the soak time (7 days unless the
      target's `delivery.toml` says otherwise);
    - the flag is at `everyone`, or is gone from the code, and has been
      for the soak time;
    - nothing in `main` still reads or writes what the remove drops.

    The check runs twice: as a merge check, so a remove that is too
    early can't land, and again in CD right before the migration is
    applied, so a shift back since the merge stops it. Nobody can wave
    it through; an exception is a break-glass with Jim's approval on
    record.
31. **A remove keeps a copy, so its way back restores data.** A reverse
    migration alone would bring back empty columns. So a remove moves
    what it takes out into a `retired_` table in the same database, and
    its down migration puts it back. A later **purge** migration drops
    the copy, 30 days after the remove was delivered; purge is the only
    step with no way back, and the same gate holds it until then. While
    a copy exists it is personal data like any other: "Delete my
    account" erases from it too (the PRIV rules), and a copy never
    outlives 30 days.
32. **How far back we can go.** Code: any of the last 100 versions of a
    Worker. Schema and data: down migrations, one at a time, back to
    any point whose retired copies still exist, so about 30 days.
    Behind that sits D1's point-in-time restore (30 days on Workers
    Paid): it puts the whole database back to a minute, loses every
    write since, and so stays break-glass and Jim-only, with a bookmark
    recorded before every remove and purge. Past 30 days the only way
    is forward. `s1` rehearses exactly these moves before any of them
    touches production: up, down, up again, the remove with its copy,
    and the restore.

## What it looks like for one change

A landing that touches risky data is rehearsed in `s1` first. Every
landing is deployed at 0% and checked, delivered by its target's policy,
and only then distributed to people by its flag.

```mermaid
flowchart LR
    accTitle: One change goes through deploy, deliver and distribute
    accDescr: A change that lands on main and earns the s1 tag is first rehearsed in s1 on generated data, and a failure there blocks the deploy. Otherwise, or once s1 passes, it is deployed as a version at 0 percent and checked by override. A failed check drops it before customers see it. A passing version is delivered by its policy, held for Jim, switched to 100 percent, or stepped up as a canary that shifts back, pins and pages Jim when a step fails. Once delivered, its flag moves from off through people, cohort and percent to everyone, and then the flag and the old code are removed.
    land[Lands on main] --> risk{Earns s1?}
    risk -- no --> dep[Deploy: version uploaded at 0%]
    risk -- yes --> s1[s1: rehearse on generated data]
    s1 -- pass --> dep
    s1 -- fail --> blocked[Deploy blocked, page Jim]
    dep --> chk{Smoke and status checks by override}
    chk -- fail --> drop[Dropped, customers never saw it]
    chk -- pass --> pol{Policy}
    pol -- hold --> wait[Waits for Jim in pane]
    pol -- switch --> full[Deliver: 100%]
    pol -- canary --> step[Deliver: 10%, 50%, 100% with checks]
    wait --> full
    step -- step fails --> back[Shift back, pin, page Jim]
    step --> full
    full --> flag[Distribute: off, people, cohort, percent, everyone]
    flag --> gone[Flag and old code removed]
```

## Phases

Each phase is a to-do in the epic; none needs a new vendor.

1. **Prove it** on one throwaway Worker: every Cloudflare claim above,
   plus the open questions (what cron triggers, queues and static assets
   do during a split; whether a migration can be applied before the
   upload; the affinity key).
2. **Split the shared tasks** into `deploy` and `deliver`, with `switch`
   for every Worker. From here a bad build is caught at 0%.
3. **`delivery.toml`, `chores delivery` and `hold`**, with Jim's Deliver
   button in pane, and the **`s1` gate** for the first product with
   state (Blue Eel), then the others.
4. **`canary`** with the controller, when the deploy service of decision
   0001 holds the leases.
5. **Distribute**: flag kinds and `remove_by`; cohorts; `percent`;
   experiments; kill switches and the undo order in the playbook.
6. **Pane's page** for all three.

## Downsides

- Two versions are live at once more often, so the N and N-1 checks of
  decision 0001 (migration lint, the rollback test) stop being optional.
  They are not built yet; phase 2 needs at least the migration lint.
- More moving parts in every deploy, and a second place a landing can
  wait (`hold`). Pane has to show held targets or they will be
  forgotten.
- A flag on every visible change adds branches to code. `remove_by` and
  the audit keep the count down, but only if the removal to-dos get
  done.
- Every migration now needs a down file and every remove a kept copy,
  which is more to write and review. The runner is ours to maintain,
  beside Wrangler.
- A retired copy keeps personal data up to 30 days longer in a second
  place. Deletion has to reach it, and that is a new thing to get
  wrong, so it is one of the checks `s1` runs.
- `s1` runs after a landing, so a change that fails it is already on
  `main` and needs a fix or a revert through the gate. Running it
  before the merge would put a staging deploy token in front of
  unreviewed code, which is worse.
- Generated data is only shaped like production. A bug that depends on
  one odd real row can pass `s1`; the canary and the invariants checked
  in production are the net for that.
- `canary` says little at our traffic. Until traffic grows, its value is
  the bake time and the synthetic checks, not statistics.
- Version URLs live on `workers.dev`, outside our own hosts. The checks
  prefer the override on the real host; the first to-do confirms whether
  Version URLs can be turned off per Worker.

## Cost at scale

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (28 Workers, 7 Pages sites) | $0: versions, splits and overrides are part of Workers on every plan, and flags stay in each product's own D1. `s1` is one more Worker and database for each of about 6 products with state, inside Workers Paid's included D1 use; retired copies live at most 30 days inside the included 5 GB, and point-in-time restore is free | The controller's Durable Object requests, a few dozen per delivery, inside Workers Paid's included use | About 20 PRs: 6 for deploy and deliver, 3 for `s1`, 3 for migrations that roll back and the gate, 6 for distribute, 2 for pane |
| 5x the projects | $0 | Same; deliveries grow with landings, not with users | About 1 small PR per new target (its `delivery.toml`), none where the default fits; 1 PR per new product with state for its `s1` generator and invariants |
| 100x the projects | $0 to about $5: thousands of deliveries a day are still thousands of Durable Object requests; `s1` resets write rows, a few dollars of D1 at most | Workers Logs volume, if the error-rate check reads logs and not the metrics API | The same per target; cohort and experiment work is per product |
