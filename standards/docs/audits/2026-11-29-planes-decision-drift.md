# Planes actor: decision drift of the plane and kind rules

- Actor: planes
- Audit: decision-drift
- Target: all
- Date: 2026-11-29
- Charter: keep products independent companies, shared-plane services
  rare, and dev-plane services never called by the others.

## Since last look

First run of this actor, so there is no earlier report to compare with.
The plane rules themselves are one day old (Jim, 2026-11-28), and most
of what drifts below was decided in the two days before them.

## Scope

Every accepted decision and plan that places, adds or calls a running
service, checked against the four rules in
[planes.md](../planes.md), [decision 0021](../decisions/0021-tenant-scoped-product-data.md)
and "Products are separate companies" in `AGENTS.md`:

- `standards/docs/decisions/` 0001 to 0031 (read in full: 0018, 0019,
  0020, 0021; the rest searched for services, Workers and D1).
- Domain decisions in `forge/`, `deploy/`, `secrets/`, `risk/`,
  `bear_down/`, `homer/`, `sparkhill/`.
- The plans those decisions point to (user feedback, secrets vision,
  cookbook roadmap) and the issue files that build them.
- Where the plane labels live: `standards/reviewers.toml`, every
  `docs/project.toml`, `chores/src/tiers.rs`, `forge/ci/gate.py`.
- The code each decision describes: every `wrangler.toml`, `_headers`
  file, hard-coded `*.workers.dev`, `*.pages.dev` and Auth0 URL in
  product and shared-plane projects, and every cross-project `path`
  dependency in a `Cargo.toml`.

## Findings

### 1. Decision 0018 puts a central shared service in every product's request path

[0018](../decisions/0018-feature-flags.md) (accepted 2026-11-27) builds one
`jimhillr-flags` Worker and one `jimhillr-flags` D1. Every app's
`/api/modes` call is forwarded to it over a service binding (item 3), and
its `users` table holds every product's end users' email and name (item
2). A day later the rules changed: planes rule 1 wants a stated cost,
risk or performance reason for any shared-plane service, rule 3 wants a
product to keep working without anything another project runs, and
[0020](../decisions/0020-user-feedback-and-support.md) item 1 says "No
product's requests or data pass through another product or a central
service". The flags data is also outside 0021's tenant-scoped
`jimhillr-products` database, so it has no one-export move-out path.
Nothing is built yet (`feature-flags-phase-1-worker-and-crate.md` is
backlog), so changing it now costs nothing.

**Which should change:** 0018. Keep its app-manager design, but make
`flags` a library: each product's own Worker serves `/api/modes`, stores
modes and settings as its tenant in `jimhillr-products` through
`tenant_store`, and pane stays the management app for dev-plane tools.
Issue: [planes-amend-0018-flags-per-product](../../../issues/planes-amend-0018-flags-per-product.md).

### 2. The cookbook management app's saves call the forge at runtime

The cookbook roadmap, decision 1 (Jim, 2026-11-28, option A) and step 4,
and [manage-content-prs](../../../cookbook/issues/manage-content-prs.md),
have the management app's server, a product-plane service, commit to a
content PR through a GitHub App token. The forge is dev plane, so this
is a product-plane service calling a dev-plane service, which planes
rule 4 forbids ("never ever"). It also puts a repo-writing credential in
a product Worker. Both were decided on the same day, so no one has
weighed one against the other.

**Which should change:** needs Jim. The recommendation is to keep
"content is Markdown in the repo" and invert the direction: the app saves
pending changes to its own tenant tables, and a dev-plane job (forge
side) pulls them into the content MR on a short schedule. Dev calling
product is allowed, and no forge token lives in the product. The other
choice is a written exception in planes.md for content-as-code saves.
Issue: [planes-manage-saves-pulled-by-dev-plane](../../../cookbook/issues/planes-manage-saves-pulled-by-dev-plane.md).

### 3. Staff feedback in product pages posts to pane

[0020](../decisions/0020-user-feedback-and-support.md) item 7 and its plan
send product-owner ratings and engineering pins "to pane", and
`user-feedback-phase-8-review-extension.md` "needs pane's feedback
routes". That is code shipped inside a product calling a dev-plane
service. It runs only in a signed-in staff browser, so whether rule 4
covers it is unclear, but it would add pane's origin to every product's
`connect-src`, which SPRK-006 and 0020's own same-origin answer reject.

**Which should change:** 0020's plan. Staff feedback goes to the
product's own endpoint like everything else, and pane pulls it (the
Phase 9 export already reads D1 read-only). Issue:
[planes-staff-feedback-pulled-by-pane](../../../issues/planes-staff-feedback-pulled-by-pane.md).

### 4. `telemetry` is a shared-plane service with no stated reason

`telemetry` (shared plane in `reviewers.toml`) is one Worker on
`jimhillr-telemetry.jim-hill-r.workers.dev` that `bear_down`
(`web/src/feedback.rs`) and `controlled_chaos` (`src/telemetry.rs`,
CHAOS-006) call from the browser, with its origin in their CSP
`connect-src`. Its event schema is bear_down's A/B test (`arm`, `tab`,
`season`, `week`), product logic living in the shared plane. No decision
gives it the cost, risk or performance reason rule 1 asks for, and 0020
rejected routing products through it. bear_down's move off is tracked
(phase 7); nothing covers controlled_chaos or the dev-plane events
(`cli`, `deploy`) it also takes.

**Which should change:** telemetry needs a short decision: either state
its reason and keep it (dev-plane events only, which is allowed), or
become a library each product runs on its own origin. Issue:
[planes-decide-telemetry-plane](../../../telemetry/issues/planes-decide-telemetry-plane.md).
The per-product moves are in the
[pattern-drift report](2026-11-29-planes-pattern-drift.md).

### 5. Two documents describe a shared feedback Worker that 0020 rejected

[planes.md](../planes.md) gives "the feedback Worker (shared plane)" as its
example service, and the [secrets vision](../../../secrets/docs/plans/2026-11-secrets-vision.md)
says "The feedback Worker is a shared-plane service with its own D1
binding". 0020 item 1 says the opposite: the `feedback` project ships
crates and each product runs its own Worker. The example teaches the
pattern the rules exist to prevent.

**Which should change:** planes.md and the secrets vision. Issue:
[planes-feedback-example-is-a-library](../../../issues/planes-feedback-example-is-a-library.md).

### 6. Decision 0022 is cited everywhere and doesn't exist

`chores/src/tiers.rs`, planes.md ("Where the labels live") and the
`project.toml` files of `deploy`, `forge` and `secrets` cite "decision
0022" for `docs/project.toml`. There is no `0022` in
`standards/docs/decisions/` or its README. Only 3 of 31 top-level
projects have a `project.toml`, and only `secrets` has `plane` and
`kind`.

**Which should change:** add the record (or point the citations at
planes.md). Issue: [planes-decision-0022-missing](../../../issues/planes-decision-0022-missing.md).

### 7. Plane membership has two sources and no audit check

`standards/reviewers.toml` lists every folder's plane and is what the
gate reads. planes.md says the label lives in each `project.toml`.
Nothing checks they agree (`secrets` is the only file with both), and
REV-002 from decision 0019 ("a folder in no tier or in two") has no
implementation: `forge/ci/gate.py` `plane_of` returns the first plane
that lists a folder, so a folder listed twice is never caught, and a
new folder in no plane fails only when its first MR reaches the gate.

**Which should change:** the code. Issue:
[planes-rev-002-audit-check](../../../issues/planes-rev-002-audit-check.md).

### 8. Some projects have no kind that fits

planes.md says every project has one kind of `service`, `library` or
`tooling`. `athenaeum`, `standards`, `docs`, `issues` and `risk` are
documents and records, not code that runs or is imported, so
`planes-rename.md`'s "set both for every project" can't be done as
written.

**Which should change:** planes.md, with Jim's word. Issue:
[planes-kind-for-docs-projects](../../../issues/planes-kind-for-docs-projects.md).

### 9. One Auth0 tenant serves the dev plane and every product

`cahokia` (web, desktop, mobile), the cookbook management app and the
planned flags and pane sign-ins all use the tenant
`dev-jdadpn4pckxevrv5.us.auth0.com`. 0021 lets products share database
infrastructure only with tenant-scoped data and a one-export move-out;
nothing says the same for identity, and staff (dev plane) and end users
(product plane) sit in one user store. A product that moves to its own
company would have to migrate its users out by hand.

**Which should change:** a decision is missing. Issue:
[planes-identity-per-product](../../../issues/planes-identity-per-product.md).

## Smaller notes

- Decision 0019's tier table lists neither `deploy`, `forge`, `risk` nor
  `secrets`, which `reviewers.toml` places in the dev plane. The
  planes-rename issue rewrites the table; it should add them.
- `deploy` and `forge` `project.toml` still say "written without repo
  access, check field names", and carry `tier` but no `plane`.
- `review-roles-phase-1-model-file-tiers.md` describes work that is half
  done (`reviewers.toml` exists, with planes) in the old tier words.
- The secrets vision already holds the broker to rule 4 ("no product or
  shared service ever calls it at runtime") and plans a check for it;
  that check and `planes-dev-plane-call-check.md` should be one rule.
- Compile-time dependencies are clean: products import only `auth_sdk`
  and `design_system` (shared), and nothing outside the dev plane
  imports a dev-plane crate.

## Already tracked

- Rename tiers to planes and add kinds:
  [issues/planes-rename.md](../../../issues/planes-rename.md).
- A check for rule 4:
  [issues/planes-dev-plane-call-check.md](../../../issues/planes-dev-plane-call-check.md).
- bear_down's votes leaving telemetry:
  [bear_down/issues/user-feedback-phase-7-quickvote.md](../../../bear_down/issues/user-feedback-phase-7-quickvote.md).
- telemetry moving off `workers.dev`:
  [telemetry/issues/jimhillr-com-phase-4-move-to-subdomain.md](../../../telemetry/issues/jimhillr-com-phase-4-move-to-subdomain.md).

## Not checked

- Open, unmerged MRs on GitLab (the cookbook management app stack !42 to
  !44 and !49, forge and secrets work): this run read `main` only, through
  the GitHub mirror at `6f0590f`.
- Live sites: this audit is about decisions; no request was made to
  production.
- Decisions not yet in the repo that memory mentions (0023 monitoring,
  0033 multi-host, 0035 bug bounty).
