# 0018. Feature flags: our own flags service on Cloudflare, with a management app in each project where its app managers set modes per user

- Status: Accepted
- Decided by: Jim (2026-11-27, chose "our flags Worker, D1 and management app" on the decision card, with a management app per project and pane for platform work)
- Date: 2026-11-27
- Asked by: Jim
- Builds on: [0004](0004-database-engine.md) (D1 for data a deployed
  service writes), [0007](0007-infrastructure-as-code.md) (IaC),
  [0010](0010-credential-second-approval.md) (credential changes need a
  second approval)
- Amended by: [auth_sdk decision 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
  (proposed 2026-12-14): flags and personas per user, set in each
  app's management app and stored in the product's D1, replacing the
  central flags Worker, the `preview` state, `/preview` and pane switches

## Context

Jim (2026-11-27):

> I need to do tech selection for feature flags. One of my major initial
> needs is the ability for an admin user to change what modes an app is
> running for a particular logged in user.

and, on the first draft of this record:

> So any solution that requires PRs to change a flag is not allowed. In
> this context an admin is an application admin not me as the dev admin.
> Lets consider better nomenclature for an application admin that is in
> charge of app behavior but is not a software engineer. So the solution
> needs to provide this layperson admin the ability to alter behavior on
> an app by user without touching git.

So the first job is **per-user modes, set by a non-engineer**: a person
in charge of an app picks one of its signed-in users (an Auth0 identity,
the `sub` claim `auth_sdk` already reads) and changes which modes the app
runs in for them, for example a beta editor, a simpler layout or a
debug overlay in cahokia. They do it from a web page, with no GitHub
account, no git, no PR and no Cloudflare or Auth0 dashboard. Percentage
rollouts, A/B splits and kill switches are useful later, but not the first
need.

### What to call this person

They are in charge of how an app behaves for its users, but don't write
code, and "admin" is easily confused with Jim's own developer and
infrastructure rights. This record calls them an **app manager**, and
uses these words throughout:

| Word | Means |
| --- | --- |
| **App manager** | A non-engineer, signed in with Auth0, who manages one or more apps' modes for their users. Holds the `manager` role for each app they manage. |
| **Mode** | A named way an app can behave (a flag, in engineering terms), with a plain-language name and description, and a fixed set of choices. |
| **Setting a mode** | Choosing one of a mode's choices for one user, or for everyone in the app. |
| **Management app** | Each project's own web app where that project's app managers set modes and see the history of changes, for example a Blue Eel management app for `sparkhill/blue_eel`. For internal platform processes, pane is the management app. (Jim, 2026-11-27: "Lets not call them console. I hate that. Lets call it the management app or something like that." and "It should not be one management app. It should be one management app per project. For internal platform processes we can have the management app be pane, but for things like sparkhill webapp we need a sparkhill webapp management app.") |
| **Developer** | Jim and the agents: they add modes to an app's code and deploy it, and appoint app managers. |

Other names considered: *operator* (sounds like infrastructure),
*moderator* (sounds like content), *app owner* (sounds like it can change
anything, including who else manages), *support admin* (still "admin").
Jim can pick another; only the role name and labels change.

### What our apps look like

- **Dioxus web apps on Cloudflare Pages** (cahokia, pane, cookbook,
  bear_down). Sign-in runs in the browser through `auth_sdk` (Auth0,
  authorization code with PKCE). There is no server code behind them yet.
- **Rust Workers** built with `workers-rs` (`telemetry`, `tofu_state`).
  They compile to WebAssembly, with no Tokio runtime.
- **Blue Eel** (sparkhill) stays free of analytics and third-party scripts
  (SPRK-006).
- The repo is **public**, so nothing that names a user (an Auth0 `sub` or
  an email) can be committed.

The principles each option is judged on, from AGENTS.md: cost first and
free tiers only; fewest vendors (GitHub, Cloudflare, Squarespace
approved); open source preferred; automatable and IaC-able; no secrets in
git or OpenTofu state; good Rust support. And now, from Jim: **an app
manager changes modes without git**, and **without access to any vendor
dashboard**, since a vendor dashboard login gives far more than one app's
modes.

## Options

Money is the monthly cost. Free-tier headroom uses
[free-tiers.md](../free-tiers.md). Claude build effort is a rough count of
agent PRs, which spends the $25 a month Claude Code budget. Every option
needs a server that checks the user's Auth0 token before answering (so
nobody can ask for someone else's modes), and that is counted in each
option's effort.

| | Option | Money | Free-tier headroom | Claude effort | Open source | Rust and Workers fit | Where an app manager works, and the audit trail |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | **Cloudflare Flagship** (public beta since 2026-05-26) | $0 in beta. Pricing after GA is not announced ("we'll share more details on pricing as we approach general availability"). | Generous limits (5,000 flags an app), not yet tied to a plan | About 6 PRs | SDKs only; the service is closed | The Rust SDK needs Tokio, so it can't run in a `workers-rs` Worker, and `workers-rs` 0.9 has no Flagship binding: a Rust Worker would call the evaluation API over HTTP with a token, or use JS interop | Flagship's UI is the Cloudflare dashboard, and an app manager can't be given a dashboard login. So we'd still build our own management app, calling Flagship's API with a write token. Per-user values become lists of `sub` values inside each flag's rules, edited by a `PUT` that replaces the whole flag, so two managers' changes can overwrite each other. Its changelog records the API token, not which manager acted. |
| B | **OpenFeature with flagd** (CNCF, Apache 2.0) | $0 for the software | flagd is a long-running Go server; no approved vendor runs one free (Workers can't, Cloudflare Containers are paid) | About 7 PRs | Yes | The Rust flagd provider's in-process mode wants gRPC sync or a file system, neither of which fits a WebAssembly Worker | flagd reads flag files and has no UI or write API, so per-user changes mean editing files: ruled out by "no git". |
| C | **Unleash or GrowthBook** | Self-hosted: $0 software, but each needs a server and Postgres or MongoDB, with no free host among approved vendors. GrowthBook Cloud has a free plan with a capped number of seats; Unleash's hosted plans are paid. | Seat caps on hosted free plans | About 5 PRs, plus Jim's sign-off for a new vendor | Yes (open core) | No Rust SDK for Workers; we'd call their HTTP APIs | Both have a full UI for non-engineers, with an audit log. But it is a separate sign-in (not our Auth0), each manager takes a seat, and the UI is built for engineers running experiments, not for "change this user's mode". |
| D | **PostHog feature flags** | $0 within PostHog's free flag quota (1 million requests a month) | One more use of PostHog's free plan | About 5 PRs | Yes (MIT core) | HTTP API from Rust | An app manager would need a PostHog login, which also shows session replays and analytics: far more than they should see. **Can't be used for Blue Eel** (analytics-free), and widens PostHog's approval beyond session replay. |
| E | **Auth0 user metadata** plus an Auth0 Action that copies modes into the token | $0 | Inside Auth0's free 25,000 MAU | About 4 PRs | No | Works everywhere, since modes ride in the token `auth_sdk` already verifies | Managers can't use the Auth0 dashboard, so we'd build the management app anyway, and its backend would need a Management API token with `update:users`, which can change **any** user's profile in every app. Changes only reach the user at their next sign-in or token refresh. |
| **F** | **Our own small service**: a `jimhillr-flags` Worker in Rust, modes and settings in D1, and a management app per project for its app managers, built from one shared component crate | $0 | 1 Worker (budget 25), 1 Pages project per project that has managers (budget 25, 8 used), 1 D1 database (of 10), a few hundred D1 rows a day (of 100,000 written, 5,000,000 read) | About 6 PRs | Yes, ours | Pure Rust, `workers-rs` with the `d1` feature, the same shape as `tofu_state`; the management app is Dioxus, like every other app | The management app signs managers in with the same Auth0 accounts, shows only their apps, and writes a history entry with every change, naming the manager. No vendor dashboard and no git. |

### Why not A to E

The "no git" and "no vendor dashboard" rules mean **every** option needs
our own management apps for app managers: no vendor's UI can be handed to a
non-engineer safely, and none gives each project its own management app
with its own name and users. Once we build them, the vendor only stores
and evaluates values, which D1 and a small Worker do for free.

- **A, Flagship**, stays the best vendor fit (it is Cloudflare), but its
  price after the beta is unknown, it doesn't run in our Rust Workers
  without a token or JS glue, and per-user values inside flag rules invite
  lost updates. Worth another look at GA (see "Revisit").
- **B, flagd**, keeps flags in files, which is what Jim ruled out.
- **C, Unleash or GrowthBook**, is a new vendor or a server to host, with a
  separate sign-in and seats for every manager.
- **D, PostHog**, shows managers analytics they shouldn't see, and can't
  serve Blue Eel.
- **E, Auth0 metadata**, needs a token that can edit every user, and
  changes wait for the next sign-in. Auth0 stays the home for **roles**
  (who manages which app), not for modes.

## Decision

Option F. Each item is a default, so Jim can answer "yes to all".

1. **Developers declare an app's modes in its code; app managers set
   them.** Each app lists its modes with the `flags` crate (item 5): a key,
   a plain-language name and description, the choices, and the default.
   Adding a mode is a code change, since code has to act on it. On every
   deploy, a CI step publishes the app's list of modes to the flags
   Worker, which adds new ones, updates names and descriptions, and marks
   ones no longer in the code as retired (kept, hidden). Everything an app
   manager changes, which choice each user gets and the default for
   everyone, lives only in D1 and never in git. A mode's default in code
   is used only until a manager sets one, and whenever the Worker can't be
   reached.
2. **One D1 database, `jimhillr-flags`**, created by the `infra`
   cloudflare stack. It holds runtime data a deployed service writes, which
   decision 0004 allows, and which the public repo couldn't hold anyway:
   - `modes (app, key, name, description, choices, code_default, retired)`
   - `settings (app, key, sub, choice, set_by, set_at, expires_at)`,
     where an empty `sub` is the setting for everyone in the app
   - `users (app, sub, email, name, last_seen)`, filled in when a signed-in
     user first opens the app, so managers can find people by name or
     email without a Management API token
   - `history (id, at, actor_sub, actor_email, app, key, sub, before,
     after, reason, request_id)`, append-only
3. **The `jimhillr-flags` Worker**, built with `workers-rs` and the `d1`
   feature:
   - `GET /v1/apps/{app}/modes` returns the caller's choice for every mode.
     It needs an Auth0 **access token**, verified against Auth0's public
     keys (signature, issuer, audience, expiry), and takes `sub` **only**
     from that token. Without a valid token it returns the defaults.
   - The Worker has no public route of its own for apps. Each app, and each
     management app, calls `/api/modes` and `/api/manage/*` on **its own
     origin**, and its own Worker or Pages Function forwards the call to
     `jimhillr-flags` over a Cloudflare service binding. So no app needs
     CORS or a new `connect-src`, which keeps Blue Eel's "connects only to
     itself" rule (SPRK-006) intact, and the flags Worker can't be reached
     from the internet at all.
   - `/v1/manage/*` (list modes, find users, set or clear a choice, read
     history) needs an access token whose `permissions` claim holds
     `manage:{app}` for the app in the path. Auth0 adds that claim from the
     manager's role (Auth0 role-based access control, on the free plan). A
     manager of cahokia gets a 403 on every other app.
   - `POST /v1/apps/{app}/catalog` is the deploy step's call from item 1.
     It takes a token held only by the deploy job (minted by Infra Mint,
     decision 0011), and it can only change the list of modes, never a
     setting.
   - Every change to `settings` and its `history` row are written in one
     D1 batch, so there is no change without a history entry. The Worker
     never updates or deletes `history`, and SQLite triggers reject it.
   - A choice must be one of the mode's declared choices; anything else is
     a 400.
4. **Each project has its own management app; pane is the one for
   internal platform processes.** A project with app managers gets a
   Dioxus app at `<project>/manage`, deployed as its own Pages project
   `jimhillr-<project>-manage` (for Blue Eel, `jimhillr-sparkhill-manage`),
   signing in through `auth_sdk`. It carries the project's own name, look
   (its `design_system` theme) and user guide, and shows only that
   project's modes and users, so a Blue Eel manager never sees cahokia.
   It is a separate app, not a hidden page in the product, so managers'
   pages never ship to every user and can have a stricter CSP. Modes for
   internal platform processes (the agent loop, triage, the repo's own
   tooling) are managed in pane by developers, once pane has its
   Cloudflare Access sign-in (pane Phase 3); until then pane only shows
   history.

   The pages are the same everywhere, so they are built once, in a shared
   crate `manage_ui` (Dioxus components): the project's modes in plain
   language; a search for a user by name or email; each mode's choice for
   that user with a dropdown to change it, a required "why" and an optional
   "until" date; the setting for everyone; and the full history of
   changes, all written for someone who has never seen the code. A
   project's management app is then a thin shell, its branding and its
   user guide, so each new one is a small PR.
5. **A shared Rust crate, `flags`**, gives apps one small,
   OpenFeature-shaped API (`mode("editor")` returning the user's choice,
   with the default from code) for Dioxus apps and Workers alike, plus the
   list of modes the deploy step publishes. It fetches once per session,
   caches the answer, and falls back to the code defaults when the Worker
   can't be reached, so an outage never breaks an app. Keeping the
   OpenFeature shape means a later move to Flagship, or any OpenFeature
   provider, changes the crate and the Worker, not every app.
6. **Developers appoint app managers in Auth0, never in git.** Each app
   has an Auth0 role, `{app}-manager`, carrying the `manage:{app}`
   permission. The roles and permissions are IaC (the `infra` auth0
   stack), which is a credential change under decision 0010 and applies
   only after Jim's second approval. **Who holds a role** names a person,
   so it can't be in the public repo: Jim assigns it in the Auth0 dashboard,
   following a runbook added with phase 2, and a settings check in the
   weekly digest lists every manager so Jim can confirm the list. A pane
   page for Jim to appoint managers can follow later.
   *Replaced 2026-12-07 by [auth_sdk decision 0001](../../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md) (proposed): roles live in a public schema and grants are sealed files in the repo.*
7. **Modes never grant permissions.** A mode changes how an app looks or
   behaves for a person; it is never what lets someone read or change data
   they otherwise couldn't, and never makes someone a manager. Who may do
   what stays in Auth0 roles. Anything privileged a mode turns on is also
   checked on the server. A CI check refuses modes named like permissions
   (`admin`, `role`, `manager`, `superuser`, `bypass`).
8. **Developers see what managers do.** Pane shows each app's recent
   history (counts by mode, any setting with no end date), read through a
   read-only token, and the weekly human issues digest summarises the week.

## Threat model

Setting someone's modes is a privileged action, and the people doing it
are not engineers, so the flags Worker and the management app each get a
`docs/threat.toml` when they are built. The main threats:

| STRIDE | Threat | Mitigation |
| --- | --- | --- |
| Spoofing | A user asks for another user's modes, or pretends to be a manager | `sub` and permissions come only from a verified Auth0 access token; `/v1/manage/*` checks `manage:{app}` for the app in the path |
| Spoofing | A manager's account is taken over (phished password, shared laptop) | Managers must use multi-factor sign-in, enforced by an Auth0 Action for anyone holding a manager role (the factors the free plan offers are confirmed in phase 2); short-lived access tokens; the management app signs out after inactivity |
| Tampering | A manager changes an app they don't manage, or sets a value the app doesn't expect | Permission per app; choices must be one of the declared ones |
| Tampering | Two managers change the same setting at once | Each write names the value it replaces; a stale write gets a 409 and the management app reloads |
| Tampering | An agent ships Worker or management app code that weakens the checks | Agents can merge code, as with pane in decision 0010. Contained by item 7 (a mode can't grant access), the append-only history, pane and the digest showing every change (item 8), and code review on every PR touching the flags Worker or management app (a protected path for the reviewer account) |
| Tampering | The deploy token is used to change settings | It can only publish the list of modes (item 3), never a setting |
| Repudiation | A manager denies a change | Every change has a history row written in the same batch, naming the manager from the verified token, with before and after, the reason and a request id; the table rejects updates and deletes; managers see the same history in the management app |
| Information disclosure | A manager sees more about users than they need | The management app shows only users of apps they manage, and only name, email, last seen and modes; nothing else about them is stored |
| Information disclosure | User ids or emails leak | They live only in D1, never in the repo, logs, pane's snapshot or error messages; `users` rows are deleted after a year without a visit |
| Denial of service | Flooding uses up the free 100,000 Worker requests a day | Apps fetch once per session; the Worker rate-limits per user and per IP; on any failure apps use code defaults, so the worst case is everyone gets defaults |
| Elevation of privilege | A mode is used as a back door to admin features, or a manager makes themselves or others managers | Item 7; manager roles are assigned only by Jim in Auth0 (item 6), and no Worker or management app token can assign roles |

What it doesn't protect against: Jim's own Auth0 account being taken over
(use a passkey), and someone with D1 write access through the Cloudflare
deploy token editing the tables directly. The deploy token already has D1
Write (`jimhillr-deploy`); the weekly digest compares `settings` with
`history` and reports any setting with no matching history row.

## Phases

1. **The `flags` Worker, D1 schema and the `flags` crate**, with tests for
   token and permission checks, the batch write, stale writes and the
   append-only triggers, and the Worker's threat model and
   `docs/cost.toml`. About 2 PRs.
2. **IaC and Auth0**: the D1 database and Worker in the cloudflare stack;
   the Auth0 API, its permissions, the manager roles and the
   multi-factor Action in the auth0 stack (credential change, Jim's second
   approval); the catalog token in Infra Mint; the runbook for appointing
   a manager; `standards/settings.toml` entries. About 1 PR.
3. **The `manage_ui` crate** of shared management pages, with tests and
   its threat model. About 1 PR.
4. **First project: cahokia**, with one real mode, the deploy step,
   `cahokia/manage` (`jimhillr-cahokia-manage`) with its user guide
   written for app managers and its evals, pane's history view, and an
   eval that checks the default and a manager's setting end to end. About
   2 PRs.
5. **Each later project** (Blue Eel next, when it needs modes): its modes,
   the `/api/*` forwarding route and its management app. About 1 PR each.
   Blue Eel has no sign-in today, and per-user modes need one, so that
   project first needs a decision on adding Auth0 sign-in alongside
   SPRK-006; its management app never adds a third-party script to the
   learner app.

## Cost

$0 a month. One Worker (budget 25), one Pages project per project with
app managers (budget 25; 8 are used, so about 10 projects fit before the
budget needs another look), one D1 database (of 10) with a few hundred rows written a day
at most, and an Auth0 API and roles on the free plan. Each manager counts
as one of Auth0's free 25,000 monthly active users. No new vendor. One new
secret, the catalog token, minted and rotated by Infra Mint. Claude build
effort is about 6 PRs to the first project's management app, then about 1
PR per project.

## Revisit

Look at Cloudflare Flagship again when it reaches general availability, if
its free plan covers our usage and `workers-rs` gains a binding: the
Worker could then store values in Flagship behind the same management apps. The
`flags` crate's OpenFeature shape keeps that change out of the apps.
Percentage rollouts and A/B splits, if we need them, are added to the
Worker first and are the other trigger to revisit.

## Consequences

- Each project's app managers change its modes for one user, or everyone,
  in that project's management app, with no git, PR or vendor dashboard;
  every change is in the history. Internal platform modes are managed in
  pane.
- Developers add a mode with a code change and a deploy; they never set a
  user's mode through git.
- The tech radar lists Flagship and OpenFeature in Assess, and flagd,
  Unleash and GrowthBook in Hold, with this record as the source. Since
  2026-12-12 it also lists edge flags in Trial (amendment below).
- Apps gain one network call per session, cached, with defaults on failure.

## Amendment: edge flags for unreleased features on our sites (Jim, 2026-12-12)

Jim, 2026-12-12: "Since the sponsor buttons are live on the Internet they
should probably exist behind a flag so that only I can see them when
testing. How can we implement feature flags in production for this kind of
use case?" Offered three ways, he chose **edge flags** ("Edge flags is
fine, but let's make sure this is documented in our tech radar for feature
flagging because I think we had made a different decision in the past").

### What changes

This decision was about **per-user modes set by app managers** in signed-in
apps, and that part stands. It never covered the other everyday need: a
developer ships a feature dark, sees it on the live site alone, and turns
it on for everyone when it's ready. Our sites are prerendered HTML with no
JavaScript (WEB-201) and no sign-in, so nothing in the page can ask who is
looking, and the flags Worker of item 3 was never built. So, for that
need, **edge flags**:

1. **A flag has three states: `off`, `preview` and `on`.** A site declares
   its flags in code (key, plain description, default `off`), as item 1
   says for modes, and marks each flagged part of a page with
   `data-flag="<key>"` when it prerenders it.
2. **A small Rust Worker in front of the site's static files decides at
   request time.** HTML requests run the Worker first (`run_worker_first`);
   every other file stays a free static asset. The Worker reads the site's
   flag states from its own Workers KV namespace (`jimhillr-<project>-flags`,
   so each project stays independent), and removes each flagged element
   (with Cloudflare's `lol_html` HTML rewriter) unless its flag is `on`, or
   `preview` and the visitor is a previewer. It fails closed: when KV can't
   be read, every flag takes its code default, `off`.
3. **A previewer is someone Cloudflare Access lets in.** A `/preview` path
   on the site is an Access application whose policy allows only members
   of the Cloudflare account (Jim), the same policy pane uses. Signing in
   there sets the `CF_Authorization` cookie; the Worker verifies it against
   the team's keys with the Access check pane already has
   (`pane/cloudflare/src/access.rs`, moved to a shared crate). Pages that
   differ by visitor are sent `Cache-Control: private`.
4. **Flipping a flag needs no git.** Jim flips a site's flags on a pane
   page behind pane's Access sign-in, which writes the KV value. Each flip
   also appends a line to a `flags` data branch (one file per site, the way
   `claims` works), so the history is in the repo for agents (decision
   0004, amendment of 2026-12-07). The live value has to sit in KV, not the
   repo: a deployed site can't read the repo at request time (GitHub is
   only a forge).
5. **Releasing a feature means setting it to `on`, then deleting the flag
   in code** once it has been on for a while.
6. **Until the edge Worker ships, the flagged part is left out of the
   public build.** Each site's build takes `--preview on` to render
   everything for checks, and the public deploy leaves unreleased parts
   out (the `Features` type in [`me`](../../../me/src/lib.rs) and
   [`www`](../../../jimhillr/www/src/lib.rs)). The sponsor buttons on both
   sites are the first such parts (2026-12-12).

Per-user modes for signed-in apps (items 1 to 8 above) still follow the
original plan when an app needs them. The edge Worker can later read a
signed-in user's modes from the flags Worker as well, keeping one `flags`
crate shape for both.

### Seats

Following the vendor rule (two SaaS seats and one self-hosted, behind one
port): Workers KV with Access is the seat in use; Cloudflare Flagship is
the second SaaS seat to look at when it reaches general availability (see
Revisit); flagd, read through OpenFeature, is the self-hosted seat,
designed and off. The Worker reads flag states through one small trait,
so a seat change stays in one crate.

### Cost at scale

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (2 sites, a few hundred page views a day) | $0 | Workers Free, 100,000 requests a day across the account: only HTML requests count | About 3 PRs (shared crate and the jimhillr site, the personal site, the pane page) |
| 5x the projects | $0 | Same; still far below, since only page views of sites with flags count | About 1 PR per new site |
| 100x the projects | $5 (Workers Paid, 10 million requests) once page views pass about 100,000 a day | Workers KV Free, 100,000 reads a day: the Worker keeps flag states in memory for 60 seconds, so reads stay well under page views | About 1 PR per new site |

### Downsides

- The two sites move from Cloudflare Pages to Workers with static assets,
  which retires the Pages projects (with Jim's approval) and makes every
  page view a Worker request.
- A path-scoped Access application needs a hostname on a zone we own, so
  the preview audience works once the sites are on `jimhillr.com` hosts
  (the workers.dev move already plans that).
- The flag is only as private as the page: someone who isn't a previewer
  sees nothing of a flagged part, but anything the flagged part links to
  (the sponsor portal) is still public and needs its own guard.

### Follow-ups

The phases are issue files in [standards/issues/](../../issues/), under
the epic "Edge flags".

Phase 1 (2026-12-12) built the shared crate as
[`auth_sdk/edge_flags`](../../../auth_sdk/edge_flags/README.md) and put
the jimhillr site behind the Worker
[`jimhillr/www_worker`](../../../jimhillr/www_worker/README.md), with
three choices made on the way:

- **A Workers route, not a custom domain, takes www.jimhillr.com.** A
  custom domain can't be made while the host's record exists, and IaC
  never deletes (IAC-001), so the route takes the host over with no
  downtime; the old record and Pages project retire later (Jim,
  2026-12-12: "I don't want to over engineer this to prevent some
  downtime").
- **The KV namespace waits for phase 3,** which is the first thing to
  write it. Until then a flag's state is its code default, so the
  `sponsor` flag defaults to `preview`, not `off`; a KV failure still
  falls back to that default, never to `on`.
- **Only the home page carries flagged parts.** The Worker runs only for
  `/` and `/preview`, so the 404 page and the text files for agents
  (`index.md`, `llms.txt`) keep the build-time switch of item 6.

## Amendment: flags cost nothing when unused, on one hosting pattern (Jim, 2026-12-13)

- Status: Proposed (needs Jim's approval)

Jim, 2026-12-13, after phase 1 moved www.jimhillr.com from Cloudflare
Pages to a Worker:

> So everytime we add flags are we moving back and forth between pages
> and workers or can we architect this such that most content is pages
> and only some content is served via workers based on flags.. so if we
> ever have zero flags workers requests drop to zero?

and a minute later:

> Also, we can just have flags behind the standard API design and create
> a third option which is flags

### What the docs say (read 2026-12-13)

- Workers static assets: "Requests to static assets are free and
  unlimited. Requests to the Worker script ... are billed according to
  Workers pricing." Pages says the same of its static files, and bills
  Pages Functions as Workers requests. So **Pages and Workers static
  assets cost the same for static content**: the cost switch is not which
  product hosts the site, it is which paths run code.
- `run_worker_first` takes an array of up to 100 path patterns (`*`
  globs, `!` exclusions). Only matching requests run the script; the rest
  are free asset requests. A Worker with no `main` is assets-only and
  never runs a script.
- On the free plan, a `run_worker_first` path over the daily 100,000
  requests gets a `429`, not a fallback to the static file.
- A call from one Worker to another over a service binding is not billed
  as a second request (Workers Standard pricing); only the CPU adds up.
- Turning on Workers Cache makes asset requests billable.

### Decision

1. **One hosting pattern for every site: Workers static assets** (the
   shared `cloudflare-worker-assets` tasks). A site never moves back to
   Pages. A Pages site moves once, when it first needs a flag or any
   server code, not in a bulk migration, and its Pages project retires
   with Jim's approval as usual. A site with nothing flagged deploys
   **assets-only, with no script**, so it makes zero Worker requests,
   exactly like Pages.
2. **The build decides which paths run code, not a hand-kept list.** The
   prerender writes `flags.json` next to its output: each page path and
   the flag keys marked on it with `data-flag`. The deploy task generates
   `run_worker_first` from it: each flagged page (and its `index.html`
   twin), plus `/preview/*` while any flag is declared. When the manifest
   is empty, the deploy leaves the edge Worker's script out. A check fails
   the build if a flagged page isn't covered; past 100 patterns it falls
   back to one glob per folder. Phase 1's hand-written list in
   `jimhillr/www_worker/wrangler.toml` is replaced by the generated one.
3. **So Worker requests are page views of pages that still carry a
   flag.** Releasing a feature still ends by deleting its flag in code
   (amendment of 2026-12-12, item 5); the next deploy drops the page from
   the list, and with zero flags the count is zero.
4. **Flag states are an API: the third access category, `flags`.** Each
   product's API Worker (`api.<product>.jimhillr.com`,
   [cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md))
   answers `GET /v1/flags`, declared in its `docs/api.toml` with access
   `flags` beside `site-only` and `monetized`. Who may call it and what
   it may return are point 2 of cost decision 0005 and
   [cost/docs/api.md](../../../cost/docs/api.md) (rule API-009). How each
   of the product's own callers uses it:
   - **The site's edge Worker, over a service binding.** It isn't
     reachable from the internet and isn't billed as a second request.
     The edge Worker verifies the Access cookie itself, as today, and
     asks for the previewer's or the public states.
   - **Apps rendered in the browser** (Dioxus), with their site pass or
     their own signed-in token. The `flags` crate (item 5 of the original
     decision) leaves the call out when the app declares no flags, so
     these apps make zero calls with zero flags too.
   The flag store (one Workers KV namespace per product, phase 3) is
   bound only to the API Worker, which keeps states in memory for 60
   seconds. Pane writes it. A product with no API Worker yet uses code
   defaults until its first stored state, which brings the API Worker.
5. **What hides where.** A flagged part of a prerendered page is removed
   at the edge, so a visitor never receives it. A browser-rendered app
   checks flags after it loads, so its code for a hidden part still ships
   in its bundle: fine for modes, not for a feature whose existence must
   stay private, which goes in a prerendered page or behind a server
   check. Item 7 of the original decision (modes never grant permissions)
   is unchanged.
6. **No Workers Cache on site Workers**, since it would bill the free
   asset requests.

### Options

| | Option | Worker requests with zero flags | With flags | Fits our rules | Verdict |
| --- | --- | --- | --- | --- | --- |
| **A** | **Workers static assets, `run_worker_first` generated from the prerender, states from the API's `flags` category** | Zero (assets-only) | Page views of flagged pages only | Prerendered, no JavaScript (WEB-201), one hosting pattern, flags behind the standard API | **Chosen** |
| B | Keep Pages, add Pages Functions on flagged pages through `_routes.json` | Zero | Same as A | Two hosting patterns stay; a Rust Function needs Pages' advanced `_worker.js` mode, and Cloudflare now puts new features into Workers | Same cost, more churn |
| C | Flags read by JavaScript in the page | One API call per page view, on every page that loads the script | Same | Breaks WEB-201 for prerendered sites, and hidden parts ship to every visitor | Only for apps that already render in the browser (item 4) |
| D | Bake flag states in at deploy; a flip triggers a redeploy | Zero | Zero for `on` and `off`; `preview` still needs the Worker | A flip waits minutes for CI and a deploy, and deploys only come from main commits | Revisit if flagged page views near the free limit |
| E | Phase 1 as built (hand-written list) | Not zero: the home page keeps the Worker until someone edits the list | Same as A | Hand-kept list drifts from the pages | Replaced by A |

### Cost at scale

Scales are monthly active users (MAU) per product
([cost decision 0004](../../../cost/docs/decisions/0004-per-user-cost-estimates.md)):
1,000 Now, 5,000 at 5x, 100,000 at 100x, across the 8 sites on
Cloudflare today. Assumed: 20 page views per MAU a month, half of them on
a page that carries a flag while any flag exists. Hand estimate; `cost
estimate` prices it once the sites declare `[traffic]`.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0. Zero flags: 0 Worker requests. With flags: about 80,000 requests a month (about 2,700 a day) | Workers Free, 100,000 requests a day, account-wide: under 3% | About 4 PRs (generated routes, phase 3 on the API, the `flags` crate's browser call, the `me` site) |
| 5x (5,000 MAU) | $0. With flags: about 400,000 a month (about 13,000 a day) | Same: about 13% | About 1 PR per site that gains a flag |
| 100x (100,000 MAU) | $0 with zero flags. With flags on every site: about 8 million a month (about 270,000 a day), so Workers Paid at $5 (10 million included). Running the Worker on every HTML page instead would be about 16 million, $6.80 | Workers Free's daily limit would be passed, and flagged pages would get 429s: move to Workers Paid before that (an alert at half the daily limit) | Same |

### Downsides

- A page's first flag puts it on the Worker's metered path, and on the
  free plan an over-limit day answers `429` on exactly those pages.
  Keeping few flags, deleting them soon after release and the alert at
  half the daily limit are the guard.
- Moving the remaining Pages sites, one by one, still retires one Pages
  project each (with Jim's approval), but only once, when each first
  needs it.
- The edge Worker and the API Worker are two Workers per flagged product
  instead of one; the service binding keeps them one billed request.

### Follow-ups

Issue files in [standards/issues/](../../issues/), under the epic "Edge
flags": generated routes (phase 1b), the API's `flags` store replacing
the site Worker's KV (phase 3, rewritten), the browser apps' call (phase
4), and the personal site (phase 2, rewritten to deploy assets-only until
it marks a part).

## Amendment: every flag can be on for chosen people (Jim, 2026-12-23)

- Status: Accepted (Jim's own rule)

Jim, 2026-12-23: "Things behind feature flags should be able to be turned
on for a subset of users. For example I might want to turn it on for me so
I can test and preview it even though it's not ready for all users."

1. **Every flag is a per-user flag**
   ([auth_sdk decision 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)):
   declared in the app's `authz/flags.toml` and turned on for chosen people
   on its Flags page, while everyone else keeps the default. A build-time
   switch alone isn't enough, since nobody can preview it on the live app.
2. **A flag that isn't ready for everyone says why.** `people_only =
   "sponsorship is live"` lets the admin turn it on for chosen people and
   refuses **On for everyone** until a PR takes the line out. The runway
   bar in Blue Eel is the first
   ([design_system decision 0004](../../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md#amendment-the-bar-is-behind-flags-jim-2026-12-23)).
3. **A preview never widens what someone may do** (item 7 above): it
   changes only how the app looks and behaves for them.

Where each app with unreleased parts stands:

| App | Today | To-do |
| --- | --- | --- |
| Blue Eel | Per-user flags | None |
| www.jimhillr.com | `/preview`, for Cloudflare account members only | [Phase 6](../../../jimhillr/issues/flags-personas-6-www-off-preview.md) |
| Bear Down | No sign-in, so no per-user flags | [Phase 7](../../../bear_down/issues/flags-personas-7-bear-down.md) |
| The personal site (`me`) | Build-time switch only | [Per-user flags](../../../me/issues/flags-for-chosen-people.md) |

Any other app adds per-user flags with its first flag. Cost: $0 at every
scale in decision 0007's table.
