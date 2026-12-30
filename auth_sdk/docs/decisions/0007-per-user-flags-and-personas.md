# 0007. Per-user flags and personas: one pattern for every app, set in its management app

- Status: Accepted (Jim chose "Approve as written", 2026-12-14)
- Date: 2026-12-14
- Asked by: Jim
- Amends: [standards decision 0018](../../../standards/docs/decisions/0018-feature-flags.md):
  its original items 2 to 4 (one central `jimhillr-flags` Worker and D1)
  and its amendment of 2026-12-12, items 3 and 4 (the `preview` state,
  the `/preview` Access path and flipping in pane). The 2026-12-13
  amendment (zero Worker requests with zero flags, `run_worker_first`
  from the prerender, `GET /v1/flags` as the API's `flags` category)
  stands; only where states are stored and who counts as a previewer
  change.
- Builds on: [decision 0006](0006-admin-is-an-in-app-role.md) (admin is
  an in-app level), [decision 0002](0002-one-admin-appoints-access-levels.md)
  (the shared People and access page),
  [standards decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (one D1 database per product),
  [cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)
  (the `flags` API category)
- Must not weaken: [sparkhill decision 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
  (guardian, learner and expert rights, consent, the timed learner
  session)

## Context

Jim, 2026-12-14, after trying the sponsor buttons at
`www.jimhillr.com/preview`:

> Preview didn't seem to work. Also, we should probably surface these
> feature flags through a similar mechanism as blue eel rather than a
> /preview endpoint. I want all the apps to function in similar ways.
> These are repeatable patterns. What would be nice is a way to flip a
> flag for a particular user (in this case me), to see what different
> user personas would look like. This would be beneficial for other apps
> as well where I can turn on a persona for my account such that I don't
> need a slew of accounts to try different flags and personas.

and a minute later:

> Having the persona functionality be surfaced for use during testing
> would also be massively beneficial to ensure each persona has the
> correct behavior.

Today there are two flag patterns. Blue Eel's experts pick modes in its
management app (sparkhill decision 0004, by setup link, since learners
have no accounts). The jimhillr site uses edge flags: a `preview` state
shown to whoever passed Cloudflare Access at `/preview`, with states
meant to be flipped in pane. Neither knows who a person is in the app,
so neither can flip a flag for one user, and neither can show Jim what a
new fan, a guardian or a sponsor sees without making accounts for each.

### Why `/preview` didn't work

The live setup checks out (read 2026-12-14 through the Cloudflare API):
the `www.jimhillr.com/*` route runs `jimhillr-www`, the `/preview`
Access application exists with the account-members policy, and the
Worker has `ACCESS_TEAM` and the matching `ACCESS_AUD`. The likely cause
is in the Worker: it passes the browser's request, conditional headers
included, straight to the static assets, and copies the asset's `ETag`
onto the page it rewrites. So after signing in, the browser revalidates
the home page it cached before, the assets answer `304 Not Modified`,
the Worker returns that 304 as it is, and the browser shows its cached
copy with the sponsor parts removed. A fix (strip `If-None-Match` and
`If-Modified-Since` before reading an HTML asset, and drop `ETag` and
`Last-Modified` from rewritten pages) is
[PR 1604](https://github.com/jimhillr/monorepo/pull/1604), so the sponsor preview works until
the site moves to this design.

## Words

| Word | Means |
| --- | --- |
| **Flag** | A named switch an app declares in code (0018's "mode"), with plain-language choices and a default. |
| **Flag state** | For everyone: `off`, `on`, or `some` (on only for the people listed). Replaces `preview`. |
| **Per-user setting** | One person's choice for one flag, which wins over the state for everyone. |
| **Persona** | A named kind of user an app declares in code (new fan, guardian, learner, expert, sponsor), with the flag choices, the level to view as, and the sample data that make the app look as it does for them. |
| **Tester** | A level every app has, beside `admin`, that may only turn personas on for themselves. |

## Options

| | Option | Money now, 5x, 100x | Verdict |
| --- | --- | --- | --- |
| **A** | **Flags and personas in each product's own D1, set in its management app; personas declared in code, turned on for your own account only, narrow-only, with sample data for roles you don't hold; the same declarations drive the tests; sites sign people in at the edge instead of `/preview`** | $0, $0, $0 with zero flags; Workers Paid ($5) only past 100,000 flagged page views a day, as 0018's 2026-12-13 amendment | **Recommended** |
| B | Keep `/preview` behind Access for sites (with the fix) and do per-user flags only in signed-in apps | $0, $0, $0 | Two patterns, which Jim asked not to have; Access knows only account members, so nobody else can ever be a previewer |
| C | One test account per persona (seeded Auth0 users) | $0, but each counts as an Auth0 user, and each is a password to keep | What Jim asked to avoid; accounts drift from what the code declares |
| D | Cloudflare Flagship targeting rules by user | $0 in its beta, price after GA unannounced (0018) | Flags only, no personas; user ids inside flag rules; stays 0018's second SaaS seat |
| E | Persona as "log in as another user" (impersonation) | $0 | Lets an admin act with a real person's rights and data; against sparkhill 0006 and user trust first |

## Decision

1. **One pattern for every app: flags are set in its management app.**
   The shared People and access crate (`auth_sdk/access_ui`, decision
   0002) gains a **Flags** page and a **Personas** page, so every
   management app (`manage.<site>.jimhillr.com`) has them by depending
   on it; 0018's planned `manage_ui` crate is folded in. On Flags an
   admin sees each declared flag with its description, sets its state for
   everyone (`off`, `on`, `some`), and sets or clears one person's
   choice, picking them from the people the app already knows (as
   decision 0006 item 2: nobody types an ID), with a required "why" and
   an optional end date. Blue Eel's learner modes stay setup links
   (sparkhill decision 0004), since learners have no accounts.

2. **States live in the product's own D1, behind its `flags` API.**
   `product_db` tables, per product (decision 0021), holding `sub`s and
   never emails: `<tenant>_flag_states`, `<tenant>_flag_users` and an
   append-only, hash-chained `<tenant>_flag_history` (the
   `access_history` pattern), with every change and its history row
   written in one batch. `GET /v1/flags` on `api.<product>` (cost
   decision 0005's `flags` category) answers the caller's resolved
   choices: their per-user setting, else the state for everyone, else the
   code default, failing closed to the default. The everyone-states are
   kept in memory for 60 seconds; one per-user read per session. This
   replaces the per-product KV namespace and pane switches of 0018's
   amendments (no KV, nothing flipped in pane), and the central
   `jimhillr-flags` Worker of 0018 item 3, which was never built.

3. **Sites sign people in at the edge, so `/preview` goes.** A
   prerendered site with a flagged part gets "Sign in" with the shared
   jimhillr account (Auth0, standards decision 0027) handled by its edge
   Worker: `/signin` and `/auth/callback` run the authorization code flow
   with PKCE and set a short-lived `HttpOnly`, `Secure`,
   `SameSite=Lax` session cookie on the site's own host; no JavaScript,
   so WEB-201 holds. On a flagged page the edge Worker asks the API for
   that person's flags over the service binding. Those two paths are
   added to the generated `run_worker_first` only while the site has a
   flag, so zero flags is still zero Worker requests. Flagged pages are
   sent `Cache-Control: private, no-store` with no `ETag`. Once
   www.jimhillr.com is on this, the `/preview` Access application is
   retired (Jim's approval, `standards/resources.toml`) and the
   `preview` state is removed from `auth_sdk/edge_flags`.

4. **Personas are declared in code, next to the flags.** Each app has a
   `personas.toml`: a key, a plain name and description, the flag
   choices, an optional level to view as (from its `levels.toml`), and
   an optional named sample-data set the app's code knows how to load
   (for Bear Down "new fan", no team picked; for Blue Eel "guardian", a
   sample family). A check (`chores personas`, PER rules) fails a
   persona naming a flag, level or sample set the app doesn't declare.

5. **You turn a persona on for yourself only.** Admins and testers see
   the Personas page and a switcher in the account menu of the app
   itself. Turning one on is a per-user setting on your own `sub`, with
   a history row, that ends by itself after 8 hours or at sign-out. Nobody
   can turn a persona on for someone else, and no level but `admin` and
   `tester` sees the switcher. While it is on, every page shows a banner
   naming it with a **Stop** button, and the app's telemetry marks the
   session synthetic (`x-jimhillr-synthetic`), so persona visits never
   count in product numbers or money.

6. **A persona only narrows; it never grants.** 0018 item 7 (flags never
   grant permissions) holds for personas:
   - The server checks every call against the account's real levels
     intersected with the persona's level, so viewing as a lower level
     hides admin powers and can never add one.
   - For a role you don't hold (guardian, learner, sponsor), the persona
     works only on sample data: rows marked `sample` in the product's D1,
     created from the declared set, readable and writable only by
     persona sessions, while a persona session can never read or write a
     row that isn't `sample`. So a persona never reaches a real person's
     data, consent, grants or payments.

7. **Blue Eel's safety rules stand unchanged.** Its personas (guardian,
   learner, expert, educator) run only on a sample family: a sample
   guardian with sample learners that have no real progress or drawings.
   The learner persona is a timed learner session (sparkhill 0006 item 4)
   on a sample learner, with guardian features off; stopping the persona
   ends it. Persona switching is unavailable inside any real learner
   session, consent levels and grants can't be given or changed by a
   persona, and no persona writes to a real learner or to the consent
   file. Adult confirmation is not skipped, since only admins and
   testers, already adults by sparkhill 0006 item 2, can use personas.

8. **The same personas drive the tests.** Each declared persona has at
   least one end-to-end test that runs the app as it (PER rule):
   - A Playwright fixture `as_persona("<key>")` and a Worker test helper
     sign in a synthetic account, turn the persona on and load its sample
     set, against `wrangler dev` with local D1 (performance decision 0002:
     never against anything Cloudflare runs).
   - Synthetic accounts come from a test-only token signer behind a
     `test-identities` Cargo feature, never in a release build; the build
     check fails a release bundle that contains it.
   - Production evals as a persona need a real eval account holding the
     `tester` level and its stored credentials, a secret. We make none:
     personas run only before a release
     ([evals decision 0002](../../../evals/docs/decisions/0002-two-piles-of-evals.md),
     item 6, 2026-12-29).

9. **Approvals and tracking (iam decision 0001).** Flags and personas
   change how an app looks and behaves, never what anyone may do (items
   6 and 0018 item 7), so like decision 0006's levels they are the
   product's own data: approved in the app by its admins with
   multi-factor sign-in, tracked in the append-only history, and
   summarized as counts in the weekly access-history check (flags in
   `some` or per-user settings with no end date). Granting `tester` is a
   level grant under decision 0006 item 8.

## Cost at scale

Scales are monthly active users per product (cost decision 0004): 1,000
Now, 5,000 at 5x, 100,000 at 100x. Worker requests are as in 0018's
2026-12-13 amendment; this adds D1 reads and the edge sign-in.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | D1 free, 5 million reads a day account-wide: about one read per signed-in session plus one per 60 seconds per isolate, a few thousand a day | About 7 sessions: the library and API (1), the pages and banner (1), the test personas (1), Blue Eel (1), edge sign-in (1), www off `/preview` (1), Bear Down (1) |
| 5x | $0 | Same, under 1% | About 1 session per app that adopts it |
| 100x | $0 for flags and personas; Workers Paid ($5) once flagged page views pass 100,000 a day, as 0018 | D1 reads, about 100,000 a day at most, 2% of free | Same per app; the PER check keeps personas and tests in step |

## Downsides

- **Sites gain a sign-in.** A site with a flag now handles a session
  cookie, which `/preview` left to Access. It is the shared Auth0 pool
  and the code lives once in `auth_sdk/edge_flags`, with its own risk
  model entries (cookie theft, login CSRF via the PKCE `state`).
- **A bug in the narrowing check could show real data under a
  persona.** Guarded twice (the level intersection and the `sample` row
  rule), each with tests, and personas are only for admins and testers.
- **Hidden parts of browser-rendered apps still ship in the bundle**
  (0018's 2026-12-13 amendment item 5), with or without personas.
- **Sample data must be kept up.** A persona whose sample set no longer
  fits the app breaks its test, which is the point of item 8.

## Follow-up

Issue files, one per phase (epic "Flags and personas"):

1. auth_sdk: flags and personas library and API: done, in
   [`auth_sdk_authz::flags`](../../authz/README.md#flags-and-personas) and
   `chores personas`; its browser reader (phase 1b): done, in
   [`auth_sdk::flags`](../../README.md#flags-in-the-browser) and
   `auth_sdk_authz::flags::codegen`
2. auth_sdk: Flags and Personas pages, the banner and the tester level:
   done, in [`access_ui`](../../access_ui/README.md#flags-and-personas)
   and `design_system_dioxus::PersonaBanner`
3. auth_sdk: test personas: done, in `auth_sdk_token_check`'s
   `test-identities` feature (the signer, `as_persona` and the Playwright
   fixture), rule PER-006 and
   [test personas](../../../standards/docs/testing.md#test-personas);
   no production evals as a persona
   ([evals decision 0002](../../../evals/docs/decisions/0002-two-piles-of-evals.md),
   item 6)
4. sparkhill: Blue Eel flags and personas: done, in Blue Eel's API Worker
   ([`src/flags.rs`](../../../sparkhill/blue_eel_manage_worker/src/flags.rs),
   [`src/persona.rs`](../../../sparkhill/blue_eel_manage_worker/src/persona.rs))
   and its Flags and Personas pages, with each persona run against the
   real Worker under `wrangler dev`
5. auth_sdk: sign-in at the edge: done, in
   [`auth_sdk_edge_flags::signin`](../../edge_flags/README.md#sign-in-at-the-edge)
   and an Auth0 application per site in infra's `auth0` stack
6. [jimhillr: www off `/preview`](../../../jimhillr/issues/flags-personas-6-www-off-preview.md)
7. bear_down: the Worker's half (admins, testers and flags) is done, in
   [`live/src/staff.rs`](../../../bear_down/live/src/staff.rs); sign-in, the
   admin's page in the app and personas are
   [Bear Down personas](../../../bear_down/issues/README.md#flags-and-personas)

The edge flags epic in `standards/issues/` changes with it: phase 3 (KV
and pane switches) is replaced by phases 1 and 2 here, phase 4 (the
browser call) by phase 1, and phase 1b's generated routes now cover the
sign-in paths instead of `/preview/*`.
