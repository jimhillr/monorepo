# 0003. Cedar as the policy engine behind the access pattern: spike results

- Status: Accepted (Jim chose "Approve as written" in the project thread, 2026-12-09)
- Decided by: Jim
- Date: 2026-12-09
- Asked by: Jim (project thread, 2026-12-09: "I'd like us to try a spike
  now on cedar to see if it would work.")
- Builds on: [decision 0001](0001-roles-in-the-repo-sealed-grants.md)
  (sealed grants, code asks for permissions), [decision 0002](0002-one-admin-appoints-access-levels.md)
  (one sealed admin per app, appointed levels in D1, one check)
- Spike: [`auth_sdk/spikes/cedar_worker`](../../spikes/cedar_worker/README.md)

## Context

Decision 0002 settled who holds access and where it is stored. The engine
that answers the check is `auth_sdk_authz`, a parser and evaluator for a
SpiceDB-style schema that we wrote ourselves (about 2,200 lines). Jim
turned down Auth0 FGA (pricing he couldn't see) and is wary of a
home-made authorization engine, so he asked whether
[Cedar](https://github.com/cedar-policy/cedar) would do instead. Cedar is
an open source (Apache-2.0) policy language and Rust engine, started at
AWS and used by Amazon Verified Permissions. It runs as a library, with
no service.

The spike answers four questions:

1. Does it compile to `wasm32` for `workers-rs`?
2. Does the bundle fit Workers Free (3 MB compressed) and our own budget
   (PERF-701, 1 MB)?
3. How long does a cold start take, and how long does each check take?
4. Can it express our cases: the sealed admin, per-app levels and a
   relationship case (a recipe in a cookbook owned by a team)?

Jim also asked (2026-12-09) whether the ecosystem of the privacy library
we chose has an authorization engine. That library is Microsoft's
`data_privacy`, from [oxidizer](https://github.com/microsoft/oxidizer)
(chosen in the [agent observability plan](../../../operate/docs/plans/2026-12-agent-observability-zero-trust.md)).
None of oxidizer's 58 crates handles authorization, so it isn't an option
here.

## What the spike built

A Worker with `cedar-policy` 4.15 (no default features), a Cedar schema
and policies committed as files, and a `POST /check` that takes the
entities with each request, the way the D1 appointment rows and the
sealed admin would be passed in. The policies:

```cedar
@id("admin-all")
permit (principal in Level::"cookbook/admin", action, resource in App::"cookbook");

@id("curator-manage")
permit (principal in Level::"cookbook/curator",
        action in [Action::"manage", Action::"view", Action::"edit"],
        resource in App::"cookbook");

@id("owner-team-edits-recipe")
permit (principal, action in [Action::"edit", Action::"view"], resource is Recipe)
when { principal in resource.cookbook.owner };

@id("only-admin-appoints")
forbid (principal, action == Action::"appoint", resource)
unless { principal in Level::"cookbook/admin" };
```

## Results

All numbers are from this sandbox on 2026-12-09. The V8 numbers come from
the same Rust code built for `wasm32-wasip1` and run in Node, which uses V8,
the engine Workers use. They are not measured on Cloudflare: PERF-201
rules out loading anything Cloudflare runs, and the spike isn't deployed.

| Question | Answer |
| --- | --- |
| Compiles for `wasm32-unknown-unknown` with `worker-build` | **Yes**, with no changes or feature flags. Clippy is clean for wasm32 too. The Worker answered every case correctly under `wrangler dev` |
| Bundle, `wrangler deploy --dry-run`, size profile (`opt-level = "z"`, LTO, `panic = "abort"`, `strip`) | **2,435 KiB raw, 862 KiB gzip**: 28% of the free 3 MB and 86% of our 1 MB budget. An empty `workers-rs` Worker is about 44 KiB gzip, so Cedar adds about 820 KiB |
| Bundle with `opt-level = "s"` | 4,168 KiB raw, 1,134 KiB gzip: over PERF-701 |
| Per check, warm (V8) | **About 25 to 50 µs** (25 µs with `"s"`, 35 to 53 µs with `"z"`), against the free 10 ms of CPU per request |
| Per request, parsing 13 entities from JSON and checking once (V8) | **About 0.2 to 0.4 ms** |
| Cold path, first request in a new isolate (V8) | **About 50 to 70 ms of CPU**: 35 to 52 ms to parse the schema and policies for the first time, 12 to 15 ms for the first entity parse, 2 to 5 ms for the first check. Most of it is V8 compiling the wasm on first use; validating against the schema adds about 10 ms more when warm. Module compile is 10 to 18 ms |
| Cold path, natively | 2 to 4 ms in total |
| End to end under `wrangler dev` | First request 78 ms, after that 4 to 13 ms from a client, including dev-server overhead |
| Our cases | **All expressed** (6 tests in [`tests/cases.rs`](../../spikes/cedar_worker/tests/cases.rs)): the admin can do everything, `appoint` included; a curator manages but can't appoint; a team member edits their team's cookbook and its recipes but not another team's; anyone else and bad input get a deny |

What Cedar gives us that our own engine doesn't:

- **A policy language other people maintain and have checked.** Cedar has
  a formal model and proofs of its core properties (in Lean), differential
  testing against that model. A home-made engine has none of that.
- **`forbid` rules that always win**, so "only the admin appoints" holds
  even if a later `permit` is written too widely.
- **Schema validation of the policies.** A typo or a wrong type fails in
  CI, not at runtime.
- **Reasons.** Each answer names the policies that decided it (`@id`), for
  the access history.
- **Conditions on attributes and context** (time of day, IP ranges,
  expiry) when an app needs more than relationships.

What it costs:

- **Size.** About 820 KiB of the 1 MB we allow a Worker. A management
  Worker also carries its token check and its own routes, so it would sit
  at or just over PERF-701 and need a recorded exception in
  `standards/perf.toml`, though it is still far under the free 3 MB.
- **Cold-start CPU.** 50 to 70 ms on the first request of a new isolate,
  which is five to seven times the free plan's 10 ms a request. Cloudflare
  allows some short bursts, but a cold request could fail with error
  1102, and PERF-203 wants p99 under 5 ms. Management Workers get little
  traffic, so most of their requests are cold.
- **A relationship has to be loaded before the check.** Cedar decides on
  the entities it is given; it does not walk a graph in storage the way
  SpiceDB does. For our sizes (tens of appointments and teams per app)
  loading them per request is cheap. An app with deep or large graphs
  would need to load only what that check needs.

## Options

| # | Option | Money now | Verdict |
| --- | --- | --- | --- |
| 1 | Keep `auth_sdk_authz`, our own SpiceDB-style evaluator | $0 | Tiny and fast, but it is the home-made engine Jim is wary of, and every new feature (conditions, `forbid`) is ours to write and get right |
| 2 | **Cedar inside each management Worker, behind the same `check` API**, with the cold path moved off the request | $0 (open source library, no service) | **Recommended, if the cold-start step below passes** |
| 3 | Cedar in a separate authorization Worker per app, called through a service binding | $0; one more Worker per app against the free plan's Worker count | Fallback if option 2 can't fit the size or CPU budgets: keeps the app Worker small and keeps the isolate warm, at one extra hop per request |
| 4 | Amazon Verified Permissions (hosted Cedar) | About $5 per million checks (unverified) | Rejected: AWS, which the repo doesn't use, and a network call per check |
| 5 | Microsoft oxidizer ecosystem | n/a | None: it has no authorization crate |
| 6 | Hosted SpiceDB, OpenFGA or Okta FGA | See decision 0002 option 5 | Still rejected, for decision 0002's reasons |

## Decision

1. **Cedar becomes the engine behind `auth_sdk_authz::check`**, as a new
   `cedar` Cargo feature, so apps keep calling the same permission check
   and the store (decision 0002 items 4 and 5) doesn't change.
2. **Each app keeps its policies as repo files**:
   `<project>/authz/policies.cedar` and `schema.cedarschema` replace
   `schema.zed`, and `levels.toml` stays. `chores authz check` validates
   them with Cedar's validator in CI (strict mode), so Workers can skip
   validation at runtime.
3. **The sealed admin stays a sealed grant.** The Worker builds the entity
   that puts someone in `Level::"<app>/admin"` only from the opened grant.
   Any D1 row that names `admin` is refused when it is loaded, as AUZ-008
   does today.
4. **Every policy set has the `only-admin-appoints` `forbid`**, and the
   audit fails one without it.
5. **Before any app switches, one step has to pass (phase 1):** parse the
   policies when the Worker starts (`#[event(start)]`, which counts toward
   the startup limit, not a request's CPU), and use Cedar's pre-parsed
   form if that is faster. Then measure the startup that wrangler reports
   on upload against PERF-702, and the cold request's CPU in Cloudflare's
   analytics on the first real deploy. If the cold request still goes
   over 10 ms, use option 3.
6. **SpiceDB stays the self-hosted seat and the way out.** Our levels and
   simple relationships map one to one onto SpiceDB relations, so the
   vendor register entry from decision 0002 doesn't change.

## Migration

1. Phase 1: the cold-start step in item 5, in this spike folder.
2. Phase 2: the `cedar` feature in `auth_sdk_authz` and Cedar policies for
   Cookbook (`chores authz check` learns Cedar).
3. Phase 3: Blue Eel's management app uses it from the start.
4. Phase 4: remove the SpiceDB-style evaluator once no app uses it.

Each phase is an issue file in `auth_sdk/issues/` (`cedar-1-cold-start.md` to `cedar-4-remove-old-evaluator.md`).

## Cost at scale

| Scale | Apps with management access | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 2 (Cookbook, Blue Eel); about 37 projects | $0: a library | Workers CPU, 10 ms a request: a cold request needs 50 to 70 ms until phase 1 moves parsing to startup. Bundle: 862 KiB of the free 3 MB | About 3 sessions: phase 1 (1), the feature and Cookbook (1 to 2), removing the old engine (under 1) |
| 5x | About 10 apps | $0 | Same per Worker. With option 3, one more Worker per app, about 20 of the free plan's 100 Workers | About half a session per app: a policy file and a levels file |
| 100x | About 200 apps | $0 for authorization itself | Worker count, if option 3 (200 authorization Workers on one account): past the free plan unless promoted products move to their own accounts (decision 0029). With option 2, nothing extra | Same per app |

## Downsides

- About 820 KiB per Worker that uses it, so management Workers need a
  recorded PERF-701 exception.
- Cold requests may go over the free CPU limit until phase 1 shows they
  don't. This is the one result that could rule out option 2.
- A new, large dependency tree (about 85 crates) for the threat check to
  watch, though Cedar is maintained with a published security process.
- Policies are a second language to learn beside Rust; it is small and
  well documented.
- The spike measured V8 in Node and `wrangler dev`, not Cloudflare's
  edge.

## Consequences

- Jim decides: accept Cedar behind the check (with phase 1 as the gate),
  keep our own engine, or run phase 1 before deciding.
- If accepted, decision 0002's schema format (item 3) changes from
  SpiceDB-style `.zed` to Cedar, and decision 0001's `chores authz` checks
  follow.
- The spike folder is deleted once phase 2 lands or the idea is dropped.
