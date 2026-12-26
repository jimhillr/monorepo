# Planes actor: pattern drift in how running code leaves its own origin

- Actor: planes
- Audit: pattern-drift
- Target: all
- Concern: every way product-plane and shared-plane code, while it runs,
  reaches anything that isn't its own origin (another of our services, the
  dev plane, or a vendor).
- Date: 2026-11-29

## Since last look

First run of this actor. The companion
[decision-drift report](2026-11-29-planes-decision-drift.md) from the same
run covers the decisions behind these patterns; this report covers the
code and the per-project moves.

## Scope

- Every `_headers` file and every CSP built in code (`cahokia/web`,
  `cookbook/web`, `pane/web`): the `connect-src` list is the complete set
  of origins a page's code may call.
- Every `wrangler.toml`: service bindings, D1, KV, R2 and Analytics
  Engine bindings.
- Hard-coded `*.workers.dev`, `*.pages.dev`, `*.jimhillr.com` and Auth0
  URLs in product and shared-plane source.
- Planned servers in issue files and plans: the cookbook management app,
  the flags Worker (decision 0018), the feedback crates (decision 0020).
- Cross-project `path` dependencies in every `Cargo.toml` (build time,
  for contrast).

## Every way the repo does it today

| # | Pattern | Where | Planes verdict |
| --- | --- | --- | --- |
| A | Same origin only; static site or own Worker or Pages Function | `sparkhill/blue_eel_cloudflare` (`connect-src 'self'`, SPRK-006), `sparkhill/website`, `design_system/preview`, the cookbook management app's server check, pane's own Worker | The pattern |
| B | The browser calls an approved vendor directly | Auth0 (`cahokia`, `cookbook`), PostHog (`cookbook`), Cloudflare Web Analytics (most sites), the GitHub API (`pane`, dev plane) | Allowed: vendors, listed in `docs/cost.toml` and the radar |
| C | The browser calls a shared-plane Worker on another origin | `telemetry` from `bear_down` (`web/src/feedback.rs`) and `controlled_chaos` (`src/telemetry.rs`), both with `jimhillr-telemetry.jim-hill-r.workers.dev` in `connect-src` | Breaks rules 1 to 3 |
| D | A product's Worker forwards to a central shared Worker over a service binding | planned: `jimhillr-flags` (decision 0018 item 3) | Breaks rules 1 to 3 |
| E | A product's server writes to the forge | planned: cookbook management app saves as content PRs (`cookbook/issues/manage-content-prs.md`) | Breaks rule 4 |
| F | Product page code posts to pane | planned: staff-mode feedback (decision 0020 item 7) | Breaks rule 4 |

Build-time dependencies are already clean: products import only the
shared-plane libraries `auth_sdk` and `design_system`, and no product or
shared-plane crate imports a dev-plane crate.

## Which one should be the pattern, and why

**A, with B for approved vendors, and "the dev plane pulls" for anything
the dev plane needs.** A product's page talks only to its own origin; its
own Worker or Pages Function does the work with a shared-plane library and
keeps its data as its tenant in `jimhillr-products` (decision 0021). When
pane, evals, triage or the forge need that data, the dev plane reads it
(a read-only token, an export to the repo, a scheduled job), because dev
calling product is allowed and the reverse never is.

Why this one:

- It is what [decision 0020](../decisions/0020-user-feedback-and-support.md)
  item 1 and "Products are separate companies" in `AGENTS.md` already
  chose, and what SPRK-006 already enforces for Blue Eel.
- A product that moves to its own company takes its Worker, its tenant
  export and its library versions, and nothing it calls stays behind.
- It hides one decision per module (information hiding, in
  [A Philosophy of Software Design](../../../athenaeum/resources/code_quality/philosophy-of-software-design.md)):
  C leaks one shared event format into every caller, which is why
  bear_down's A/B fields (`arm`, `tab`, `season`, `week`) now sit in the
  shared plane's schema.
- It keeps credentials where they belong: E would put a repo-writing
  token in a product Worker; pulling keeps it in the dev plane.
- It costs the same: $0 on Workers Free, one Worker or Pages Function per
  product that needs a server, and no new D1 slot.

## Findings

### 1. The pattern isn't written down

planes.md states the four rules but not the shape that satisfies them, so
each design re-derives it (and 0018, the telemetry callers and the
cookbook saves each landed on a different one). Issue:
[planes-runtime-pattern-doc](../../issues/planes-runtime-pattern-doc.md).

### 2. controlled_chaos sends gameplay events to the shared Worker

`controlled_chaos/src/telemetry.rs` posts `game` and `error` events to
`jimhillr-telemetry.jim-hill-r.workers.dev`, CHAOS-006 names "the
telemetry Worker", and `web/_headers` allows its origin. bear_down's move
is tracked (phase 7); controlled_chaos has no issue. Issue:
[planes-gameplay-events-own-origin](../../../controlled_chaos/issues/planes-gameplay-events-own-origin.md).

### 3. An open issue sends every web app to the shared Worker

[report-uncaught-errors-panics-web-app.md](../../../telemetry/issues/report-uncaught-errors-panics-web-app.md)
(2026-11-26) asked for every web app's errors to go to `telemetry`, which
would spread pattern C to every product. This patch rewrites it: each web
app reports to its own origin; the `deploy` event comes from the deploy
domain (dev plane), which may call any plane.

### 4. Nothing would catch a new off-origin call

The planned rule 4 check
([planes-dev-plane-call-check](../../issues/planes-dev-plane-call-check.md))
looks for dev-plane names. Patterns C and D aren't dev plane, so they would
pass it. A product's `connect-src` is a small, static, complete list of
what its pages may call, which makes it the cheap place to check. Issue:
[planes-connect-src-check](../../issues/planes-connect-src-check.md).

## Smaller notes

- `telemetry`'s `exposure` and `feedback` kinds are bear_down's alone;
  when bear_down's phase 7 lands they should leave the shared schema with
  it, not linger as unused kinds.
- pane's planned `/api/telemetry/*` routes read one Analytics Engine
  dataset. Under the pattern, product errors live with each product, so
  pane would read each product's export instead; worth deciding with
  `planes-decide-telemetry-plane`.
- `bear_down/web/src/feedback.rs` and `controlled_chaos/src/telemetry.rs`
  hard-code the `jim-hill-r` account subdomain; moving to their own origin
  removes the hard-coded URL as well as the dependency.
- The cookbook management app's server check
  (`cookbook/issues/manage-api-token-check.md`, "write it so decision
  0018's flags Worker can reuse it") is the right shape for a shared-plane
  library, not a reason for a shared Worker.

## Already tracked

- bear_down's votes onto its own endpoint:
  [bear_down/issues/user-feedback-phase-7-quickvote.md](../../../bear_down/issues/user-feedback-phase-7-quickvote.md).
- Patterns D, E and F, and telemetry's own future, are issues from the
  [decision-drift report](2026-11-29-planes-decision-drift.md):
  `issues/planes-amend-0018-flags-per-product.md`,
  `cookbook/issues/planes-manage-saves-pulled-by-dev-plane.md`,
  `feedback/issues/planes-staff-feedback-pulled-by-pane.md` and
  `telemetry/issues/planes-decide-telemetry-plane.md`.
- The rule 4 name check:
  [standards/issues/planes-dev-plane-call-check.md](../../issues/planes-dev-plane-call-check.md).

## Not checked

- Blue Eel's live source (`jimhillr/BlueSteel`, outside this repo) and
  open GitLab MRs; `main` only, at `6f0590f`.
- Native apps (cahokia desktop and mobile, controlled_chaos desktop and
  Android) beyond their hard-coded URLs: they have no CSP to read.
- Live traffic: no request was made to any site.
