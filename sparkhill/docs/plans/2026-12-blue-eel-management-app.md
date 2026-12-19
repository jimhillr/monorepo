# Plan: Blue Eel's management app, where the domain experts review the lettering

- Status: accepted (2026-12-06). Jim approved PR 1237 and chose "Yes
  to all defaults" for the four questions below. The build is one issue
  file per phase, `sparkhill/issues/blue-eel-manage-*.md`
- Asked for by Jim, 2026-12-06: "Every change to curves or lettering
  should have a lettering version on it so we can use that version to
  provide feedback. Do we have an admin app for blue eel yet so that we
  can do much of this lettering feedback on with visibility from domain
  experts." It didn't exist yet.
- Covers: [SPRK-006](../requirements.md) (nothing a learner draws leaves
  their device), the experts' half of the
  [tracing accuracy plan](2026-12-tracing-accuracy.md) (labelled
  tracings, phase 7; the `tracing-check`, `live-feedback`, `font` and
  coming `letters` modes),
  lettering versions and the ideal letter set (both built, see the
  [tracing crate](../../tracing/README.md))
- Builds on: [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  (a management app per project, app managers, modes),
  [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (product data in tenant-scoped tables),
  [planes](../../../standards/docs/planes.md) (a product never calls the
  dev plane), and Cookbook's management app
  ([`cookbook/manage`](../../../cookbook/manage/README.md) and
  [`cookbook/manage_worker`](../../../cookbook/manage_worker/README.md)),
  the pattern this follows.
- Paths use the names after the rename (PR 1239): `sparkhill/blue_eel`
  (was `webapp`), crate `blue_eel`.

## Summary

Blue Eel's domain experts get their own web app, separate from the
learners' app: the **Blue Eel management app**. An expert signs in with
a jimhillr account and multi-factor sign-in, and can:

1. **See every letter** of each letter set (`traced` today, `ideal`
   next) at its **lettering version**, drawn stroke by stroke with its
   order and direction, beside the same letter in the other set and the
   set's contact sheet.
2. **Leave feedback on one letter at one lettering version**, which the
   other experts and Jim see straight away, reply to it, and see what
   was done about it ("changed in `ideal 1.2`").
3. **Upload labelled tracings** saved on a tablet in `compare` mode,
   instead of handing files to someone.
4. **Set up a learner's device** with a link or QR code that sets that
   learner's modes (which check, live feedback, font, letter set), so
   the expert controls move off the learners' settings panel.

Learners stay signed out and Blue Eel itself is unchanged: it still
sends nothing, and SPRK-006 holds. Only the experts' own words and the
tracings they choose to upload are stored. A daily job in the repo
copies what the agents need (open feedback, new labelled tracings, with
no names) into a pull request, so feedback turns into letter changes
with a new lettering version, and the experts see their feedback marked
done in the app.

Cost: $0 a month on free plans and approved vendors (Cloudflare, Auth0),
one more Worker, a share of one D1 database, and about 9 agent PRs.

## What the experts need, and what Blue Eel can't do

The experts are adults who judge letter shapes and tracings; Jim will
contact them himself. Today they review a contact sheet image, try
modes through a hidden `?modes` link, and save tracing files to their
own device for someone to collect
([label-blue-eel-tracings](../../../issues/human/label-blue-eel-tracings.md)).
Nothing they say is visible to each other, and nothing names the exact
shapes it is about, which is why Jim asked for lettering versions.

Blue Eel can't host this. It is a children's app with no sign-in, no
cookies and a Content Security Policy that only lets the page talk to
its own origin, and decision 0018 item 4 keeps management pages out of
the product so they never ship to every learner and can have a stricter
policy of their own.

## Design

### 1. Two crates and one Worker, the Cookbook shape

| Part | Where | What it is |
| --- | --- | --- |
| The app | `sparkhill/blue_eel_manage` | A Dioxus web app (Blue Eel's `design_system` theme), signing in through `auth_sdk`, reading the letter sets through `sparkhill_tracing` so it draws exactly what Blue Eel draws |
| Its Worker | `sparkhill/blue_eel_manage_worker`, Worker `jimhillr-blue-eel-manage` | Serves the app's build as Workers static assets (free, unlimited) and runs only for `/api/*`; checks the expert's Auth0 access token like Cookbook's Worker; reads and writes the experts' data |
| The token check | [`auth_sdk/token_check`](../../../auth_sdk/token_check/README.md) (crate `auth_sdk_token_check`), moved out of `cookbook/manage_worker` on 2026-12-08 | Cookbook's `Policy` already names the issuer, audience and permission so another Worker can reuse it. Moving it to a library keeps one copy for every management app (a shared-plane library, not a service) |

Served at `jimhillr-blue-eel-manage.jim-hill-r.workers.dev` first, like
Cookbook's, and moved to a `jimhillr.com` subdomain with Blue Eel's own
move. Never a link to GitHub from any page in it.

### 2. Sign-in and who may use it

> Replaced by [sparkhill decision 0002](../decisions/0002-blue-eel-accounts-and-roles.md)
> (2026-12-08): Auth0 holds no Blue Eel role or permission; Jim is the admin, a
> sealed grant, and appoints domain experts in the app; both are checked
> against `sparkhill/authz/schema.zed`,
> and parents, educators and learners come in later phases. The text
> below is kept as it was approved.

- The `infra` auth0 stack adds the API `blue-eel-manage`, the permission
  `manage:blue_eel`, the role `blue-eel-expert` and the multi-factor
  Action for that role, as it did for Cookbook. It is a credential change
  under decision 0010, so it applies after Jim's second approval.
- Jim gives the role to each expert in the Auth0 dashboard, never in git,
  from a runbook like
  [assign-cookbook-manager-role](../../../standards/docs/runbooks/assign-cookbook-manager-role.md);
  a human task in `issues/human/` carries it. Jim holds the role too, so
  he sees everything the experts see.
- The Worker, not the page, decides who gets in: every `/api` route but
  `/api/health` needs a token for this API with `manage:blue_eel`.
  Someone without the role sees "You can't use this app" and their
  account ID to send Jim, as in Cookbook.
- The app needs its own Auth0 application (a single-page app client).
  Cookbook's was dropped (Jim, 2026-12-19): its management app folds
  into Cookbook ([one-app-with-authz](../../../cookbook/issues/one-app-with-authz.md));
  Blue Eel's comes in the same infra change.

### 3. Lettering versions are the key for everything

Since 2026-12-08 a lettering version is a whole numbered set (`v0 (traced)`,
`v1 (rigid)`, `v2 (ideal)`) that never changes once made: new shapes are a
new version ([tracing crate](../../tracing/README.md#adding-a-lettering-version)),
so "now `traced 1.1`" below reads "now `v3`". The rest of this section
still holds.

Each letter set has a lettering version (`traced 1.0`, `ideal 1.0`) and a
short change log in its `lettering.json`, with a test that fails when a
letter file changes without a new entry ([tracing crate](../../tracing/README.md)). The management app is built from the repo, so it
bundles each set's letters at their current version, and its change log.
Every piece of feedback and every uploaded tracing records
`(set, version, letter)`. Feedback on an older version stays, marked
"about `traced 1.0`, now `traced 1.1`", with the change log line between
them, so an expert can see whether a change answered them. The app also
keeps the letter's path data with its feedback (under 1 KB), so an old
version can still be drawn after the files move on.

### 4. The pages

1. **Letters**: a grid of the alphabet for the chosen set, each letter
   with its open feedback count. Opening a letter shows it drawn
   stroke by stroke (order, direction and start dots, the same
   demonstration Blue Eel plays), the other set's letter beside it, its
   lettering version and change log, and its feedback.
2. **Feedback**: on a letter, an expert writes a note (and may tag it:
   shape, order, direction, start point, size), replies to others, and
   sees its state: *open*, *taken up* (copied to the repo), *done in
   `ideal 1.2`*. A list across letters filters by set, version and state.
   Jim and the experts see every note with its author's display name;
   nobody else does.
3. **Tracings**: upload one or many tracing files saved in `compare`
   mode. The Worker checks each one against the tracing file format
   (`sparkhill_tracing::labelled`) and the size limit before storing it,
   and the list shows each with its letter, label and version, ready
   for the scorecard.
4. **Learner setup**: the expert picks a choice for each mode (from the
   modes Blue Eel declares in code) and gets a link and a QR code. See
   item 5.
5. **Contact sheets**: each set's contact sheet at its version, side by
   side, to print or review on a big screen.

### 5. Modes per learner, without signing learners in

Decision 0018 sets a mode for a signed-in user, by their Auth0 `sub`.
Blue Eel's learners never sign in, so there is nobody to look up, and
fetching modes from a server would send a request about a learner. So
Blue Eel's modes stay on the device, and the management app writes the
link that sets them:

- The link is `https://<blue eel>/#setup=v1;tracing-check=curves;live-feedback=on;letters=ideal`.
  Everything after `#` stays in the browser and is never sent to any
  server, Blue Eel's own included.
- Opened on the learner's tablet, Blue Eel asks which learner (the names
  are already on the device) and saves those choices for them in
  `localStorage`, exactly where the `?modes` picker saves them today
  (`blue_eel/src/modes.rs`). Only choices Blue Eel declares are taken;
  anything else in the link is ignored.
- The QR code is drawn in the management app with a Rust crate, so no
  third-party service sees the link.
- Jim said the expert controls may stay visible for now, so the settings
  panel's "For domain experts" group stays until the experts use links;
  then it can go behind `?modes` again.

This is the one place the plan departs from decision 0018, and it would
be recorded as sparkhill decision 0002 once approved (recorded as
[0004](../decisions/0004-learner-setup-links.md), since 0002 became
accounts and roles). It needs no
database, no flags Worker and no change to SPRK-006.

### 6. Where the experts' data lives

- **In Blue Eel's own D1 database, `jimhillr-blue-eel`**, through
  [product_db](../../../product_db/README.md), as decision 0021 (amended
  2026-12-13: one database per product) says for every product's runtime
  data. Blue Eel management phase 3c creates the database. Tables:
  `experts (sub, display_name, last_seen)`,
  `feedback (id, set, version, letter, tags, text, author_sub, at, state, done_in, path_snapshot)`,
  `replies (id, feedback_id, text, author_sub, at)`,
  `tracings (id, set, version, letter, label, file, uploaded_by, at, state)`,
  and an append-only `history` of every change, as decision 0018 asks of
  management apps.
- **No learner data at all.** Uploaded tracings are the experts' own, or
  ones they made with other adults, and hold no names (Jim, 2026-12-06:
  "Adults only, no names"). The upload page says so and the Worker
  refuses a file with any field beyond the format's.
- **Retention**: an expert's notes stay while the letter sets are in use;
  `experts` rows go a year after a last visit, and an expert can ask Jim
  to delete theirs.

### 7. Getting feedback and tracings into the repo

> Dropped (Jim, 2026-12-15): "All blue eel data should stay in blue eel."
> Neither notes nor tracings are copied to the repo, and phase 8 (the
> daily sync) is not built. The admin marks notes *taken up* and *done
> in* by hand. The text below is kept as it was approved.

The agents change the letters, and the repo is where they look, but a
product Worker may not call the forge (planes rule 4, the same clash
Cookbook has in
[planes-manage-saves-pulled-by-dev-plane](../../../cookbook/issues/planes-manage-saves-pulled-by-dev-plane.md)).
So the repo pulls:

- A daily GitHub workflow, `sparkhill-expert-sync.yml` (listed with the
  other scheduled processes), reads Blue Eel's new tracings
  and open feedback with a read-only D1 token held only by that job, and
  opens one pull request with:
  - each tracing as a file in `sparkhill/tracing/tracings/`, where the
    scorecard already reads them, and
  - one issue file per letter with open feedback,
    `sparkhill/issues/lettering-feedback-<set>-<letter>.md`, quoting the
    notes with no names ("Expert 1", numbered per sync).
- When that PR lands, the job marks those rows *taken up*. When a letter
  PR bumps a lettering version and deletes the issue file, the next sync
  marks its notes *done in* that version, which the experts see in the
  app.
- The PR lands through the gate like any other, with the human review
  rules unchanged.

### 8. Threats, briefly

The Worker and the app each get a `docs/threat.toml` when built. The
main ones: an expert's account taken over (multi-factor, short tokens,
sign out after inactivity); someone without the role calling the API
(the Worker's token check, tested end to end like Cookbook's); a
tracing upload carrying a name or a huge file (format and size checks);
a query reaching another product's data (each product has its own
database and binding, decision 0021); the sync token misused (read-only, CI only, a
credential under decision 0010). Nothing here touches what a learner
draws.

## Phases

| # | Phase | About | Depends on |
| --- | --- | --- | --- |
| 1 | Move Cookbook's token check into a shared library crate; Cookbook uses it unchanged | 1 PR | |
| 2 | `product_db` (user-feedback phase 2), if not built by then | 1 PR | |
| 3 | Infra: the API, permission, role, multi-factor Action and app client in the auth0 stack (Jim's second approval); the Worker and its route in the cloudflare stack; the runbook and human task for giving experts the role; `standards/settings.toml` entries; `sparkhill/docs/isolation.md` for the shared tenant and Auth0 | 1 PR | 1 |
| 4 | The app shell and Worker: sign-in, the server check, the Letters page from the bundled sets with versions; user guide for experts; evals; `docs/cost.toml` | 2 PRs | 3, lettering versions |
| 5 | Feedback and replies, with history | 1 PR | 2, 4 |
| 6 | Tracing uploads | 1 PR | 5 |
| 7 | Learner setup links and Blue Eel's `#setup` handler (sparkhill decision 0004) | 1 PR | 4 |
| 8 | The daily sync job into the repo | 1 PR | 5, 6 |

Phase 7 needs no data store, so it can go first after phase 4 if the
experts' trials need it sooner.

The issue files are `sparkhill/issues/blue-eel-manage-1-*` to `-7-*`, one
for each phase but phase 2, which is the repo-wide
[product_db](../../../product_db/README.md).

## Options considered

| Option | Money | Why not |
| --- | --- | --- |
| **This plan: its own management app, Worker, `blue_eel` tenant in D1** | **$0** | **Recommended** |
| Hidden expert pages inside Blue Eel | $0 | Brings sign-in, cookies and API calls into a children's app (SPRK-006) and ships expert pages to every learner (decision 0018 item 4) |
| Feedback as GitHub issues or Discussions | $0 | Every expert needs a GitHub account, apps never link to GitHub, and the notes would be public with names |
| A shared spreadsheet or form vendor | $0 to a few dollars a seat | A new vendor for Jim to sign off, outside our sign-in, and nothing ties a note to a lettering version |
| Experts' saves straight into the repo as content PRs (Cookbook's decision 2) | $0 | Feedback would wait for an approval before others see it, and a product Worker calling the forge breaks planes rule 4 |
| A D1 database of Blue Eel's own | $0 | Uses one of the account's ten databases, which decision 0021 saves by sharing one with tenant-scoped tables; moving out later is one export |
| Learners signed in so modes follow them (decision 0018 as written) | $0 | Accounts for children, which SPRK-006 rules out |

## Cost at scale

"Projects" here are products with a management app of this shape. Free
limits from [free-tiers.md](../../../standards/docs/free-tiers.md).

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (Blue Eel, about 5 experts and Jim; Cookbook's app already there) | $0 | Workers: one more, 9 of the 25 budgeted (8 in the repo today). Others far below: a few hundred `/api` requests a day of 100,000; under 200 D1 rows written a day of 100,000 (a labelling session of 10 tracings a letter is about 520 rows over several days); about 2 MB stored of 5 GB; 6 more Auth0 monthly active users of 25,000; one GitHub Actions run a day | About 9 PRs (phases above), spread over a few days; then about 1 PR a week of letter changes from the experts' feedback |
| 5x (five products with management apps, or five letter sets and 25 experts) | $0 | Workers: one per management app; with five times the projects the account holds about 45, past the 25 budgeted but under the 100 allowed, so the budget needs Jim's look. D1 about 1,000 rows written a day and 10 MB; Auth0 about 30 users | About 3 PRs per further app, since the token check, `tenant_store` and the sync shape are reused |
| 100x (a hundred products with management apps) | $0 if each product has moved to its own Cloudflare account, as the products-are-separate-companies rule and its isolation guides expect; otherwise Workers Paid at $5 a month, which the free-tier rule forbids without Jim | Workers: 100 apps pass both the 25 budget and the account's 100. D1: about 20,000 rows written a day of 100,000 and 1 GB of 5 GB, so `tenant_store`'s per-tenant budgets matter. Auth0 about 600 users of 25,000 | About 300 PRs if each app were built by hand; a shared management pages crate (decision 0018's `manage_ui`) would cut each to about 1 PR |

No new vendor and no new paid service. One new credential (the sync
job's read-only D1 token) and one Auth0 change, both under Jim's second
approval.

## Downsides

- **Another app to keep up.** One more Worker, threat model, user guide
  and set of evals; the shared token crate and `product_db` keep most
  of it common with Cookbook.
- **Feedback reaches the agents once a day**, not at once, and only after
  the sync PR lands. Fine for letter shapes; a button Jim presses to sync
  now is easy to add later.
- **Experts' words become public in the repo**, without names. The
  feedback form says so; anything an expert wants kept private stays in
  the app (a "don't copy to the repo" box, unticked by default).
- **Setup links can be shared.** Anyone with a link can set the modes on
  their own device. That is harmless, since modes change only how Blue
  Eel checks and shows letters and never grant anything (decision 0018
  item 7).
- **`product_db` is new.** This would be its first user, so its tests are
  written before Blue Eel's data goes in.

## Questions for Jim

Each has a default, so "yes to all" works.

1. **Build it as planned**, in the phase order above, after the lettering
   versions land? Default: yes.
2. **Modes by setup link** (item 5) rather than signing learners in, as
   sparkhill decision 0002? Default: yes.
3. **Experts' feedback copied into the public repo without names**, with
   a box to keep a note in the app only? Default: yes.
4. **Name and address**: "Blue Eel management app", Worker
   `jimhillr-blue-eel-manage` on `workers.dev` until Blue Eel moves to
   its subdomain. Default: yes (the name check runs with phase 4).
