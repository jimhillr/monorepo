# sparkhill/blue_eel_manage_worker

`jimhillr-blue-eel-api`: Blue Eel's API Worker, at
<https://api.blue-eel.jimhillr.com> (SUB-002,
[cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)),
with no `workers.dev` address. Every page that calls it is in
[Blue Eel](../blue_eel/README.md) (standards decision 0044, one app per
product): guardian mode, learner sessions, sharing a learner through a
guardian's grant, and the experts' pages. Blue Eel calls it from its own origin, which
`LEARNER_ORIGINS` allows (CORS); any other site's browser gets a `403`.
It used to be the management app's Worker, under another name and
host, both retired on 2026-12-19
([resources](../../standards/resources.toml)); the folder keeps its old
name. It also serves Blue Eel's pages on <https://blue-eel.jimhillr.com>
(user feedback phase 6): a Workers route on that host sends every request
here, and the static assets are Blue Eel's built site
(`../blue_eel/dist/public`, from [`../blue_eel_cloudflare`](../blue_eel_cloudflare/README.md)'s
release), with its `_headers`. Static assets are free and unlimited, and
`run_worker_first` sends only `/api/*`, `/support/*` and the status paths
to the Rust code.

Why it's named: it began as the Worker behind Blue Eel's management app
(`blue_eel` plus `manage_worker`). The app folded into Blue Eel and the
Worker and host were renamed, but the folder was not yet
([blue-eel-api-folder-name](../issues/blue-eel-api-folder-name.md)).

## The check on every call

Every `/api` route but `/api/health` checks two things
([sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md)):

1. **Who the adult is.** Their Auth0 access token
   (`Authorization: Bearer <token>`), with the shared
   [`auth_sdk_token_check`](../../auth_sdk/token_check/README.md): an
   RS256 signature checked with WebCrypto against the tenant's published
   keys, then the issuer, the audience (`AUTH0_ISSUER` and
   `AUTH0_AUDIENCE` in `wrangler.toml`) and the lifetime. Auth0 holds no
   Blue Eel role or permission, so the policy names none.
2. **What they may do.** [`auth_sdk_authz`](../../auth_sdk/authz/README.md)
   checks `tune` and `appoint` on `blue_eel:main` against
   [`../authz/schema.zed`](../authz/schema.zed), compiled in, and the
   admins and domain experts in D1 (below), through
   `auth_sdk_authz::access::Access`
   ([admins in the app](../../auth_sdk/authz/README.md#admins-in-the-app)).
   A row it can't read counts as no row: while D1 is down nobody gets
   in, the admin included. The first admin's row is made by the first
   request that finds no admin, from the `AUTHZ_RELATIONSHIPS` secret,
   which the deploy opens from
   [`../authz/grants/`](../authz/grants/); after that the secret does
   nothing ([it goes next](../issues/admin-in-app-2-blue-eel.md)). An
   admin makes another on the Experts page, only from an adult who
   accepted the expert agreement (`asks::may_be_admin`).

A token problem answers `401` (sign in again), someone not appointed
`403`, and keys or relationships it can't read `503`. It logs the reason,
never the token or who asked.

## Routes

| Route | Needs | Answers |
| --- | --- | --- |
| `GET /api/health` | nothing | `{"status":"ok"}` |
| `GET`, `POST /api/me` | signed in | A `POST` sends the token alone as its plain-text body, so the page can ask in one trip before the app is there ([PERF-304](../../performance/docs/rules.md)); every check is the header's. Who this account is ([`src/account.rs`](src/account.rs), sparkhill decision 0008 item 3): `{"sub":"<Auth0 user ID>","email":"<verified email>","roles":[...],"waiting":{...}}`. `roles` lists each of `admin` (which includes the expert's views), `expert`, `guardian` and `educator` the account holds, none for a new account; `waiting` has `expert_requests` (the admin's count of people asking to be experts) and `attention` (the admin's count for each inbox, [`src/attention.rs`](src/attention.rs)) and `admin_changes` (for every admin: who became or stopped being one in the last 14 days) or `my_expert_request` (when they asked, while it waits) |
| `GET`, `POST /api/account/deletion` | signed in, from Blue Eel's origins | **Delete my account**, **Erase now instead** and **Keep my account** ([`src/closing.rs`](src/closing.rs)), answered by the [account service](../../auth_sdk/account_worker/README.md) over the `ACCOUNT` binding; it calls back on `/api/account/deletion/changed`, which answers 404 to anyone else |
| `GET`, `POST /api/access` | `appoint` | The Experts page, [`auth_sdk_access_ui`](../../auth_sdk/access_ui/README.md)'s `server::handle` |
| `GET`, `POST /api/access/request` | signed in | The "no access" page's request, `server::handle_request` |
| `GET`, `POST /api/flags` | `appoint` | Blue Eel's Flags page ([`src/flags.rs`](src/flags.rs), `auth_sdk` decision 0007): each flag in [`../authz/flags.toml`](../authz/flags.toml), its state for everyone and the people with their own choice, and the history; `POST` sets a state, gives the admin or an appointed expert their own choice, or clears it, each with a reason. `server::handle_flags` |
| `POST /api/agent/access`, `POST /api/agent/access/poll` | nothing | An agent asking to read the experts' feedback, and hearing what the admin decided ([`src/agent.rs`](src/agent.rs), [feedback decision 0001](../../feedback/docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md)): a code, an approve link and a poll secret, then the token, once. `feedback_worker::handle_agent_access`, within 30 calls a minute per IP |
| `GET /api/agent/feedback` | a token the admin approved, for one hour | The experts' notes, answers and closed questions' outcomes from the last 90 days, newest first, in the views [`src/agent/views.rs`](src/agent/views.rs) lists: senders as `expert-1` and so on, never a name, an email or an account ID. `feedback_worker::handle_agent_feedback`; it writes nothing |
| `GET`, `POST /api/manage/agent-access` | `appoint` | The admin's **Agent access** page: one request by its code and the live grants; `POST` approves, denies or revokes one. `feedback_manage::handle_agent_admin` |
| `GET /agent-access/<code>` | nothing | An agent's approve link: a `302` to the page in Blue Eel, with the code after the `#` |
| `GET /v1/health` | signed in | How Blue Eel is doing, for the [runway bar](../blue_eel/README.md#runway-bar) ([`src/health.rs`](src/health.rs)), the same for everyone: `{"level":"critical","mode":"normal","money":{"level":"critical"},"capacity":[{"level":"unknown"}],"as_of":"..."}`, or `{"level":"unknown","mode":"normal"}` without a report under 3 days old. The deploy puts the report in `HEALTH_REPORT` ([how](../../cost/docs/health.md#how-it-reaches-each-app)) |
| `GET /v1/flags` | nothing (a token, when sent, must pass) | The caller's own flag choices, `{"flags":{"learner_sharing":"off"},"persona":null}` ([`src/flags.rs`](src/flags.rs), rule API-009): theirs with a token that passes, the defaults otherwise; `Cache-Control: private, no-store` |
| `GET`, `POST /api/notes` | `tune` (moving a note: `appoint`) | The experts' notes on the letters and on the practice, [`src/feedback.rs`](src/feedback.rs): every note with its replies; `POST` adds a note or reply, or moves a note |
| `GET`, `POST /api/personas` | the admin or the tester level | Blue Eel's Personas page and switcher ([`src/persona/route.rs`](src/persona/route.rs), `auth_sdk` decision 0007): the personas in [`../authz/personas.toml`](../authz/personas.toml) and the caller's own history; `POST` starts or stops the caller's own persona, loading a fresh sample family, refused (409) during a real learner session. `server::handle_personas` |
| `GET`, `POST /api/questions` | `tune` (closing or reopening a question: `appoint`) | The questions Blue Eel asks its experts, [`src/questions.rs`](src/questions.rs): every question from `../docs/expert-questions.toml` with its answers, replies and outcome; `POST` answers, replies, or closes or reopens a question |
| `GET /api/start` | `tune` | How far the caller has got with the experts' **Start here** page, [`src/start.rs`](src/start.rs): counts of their own answers to the open questions, notes at the newest lettering version and uploaded tracings, and of the letters with 10 or more. It writes nothing |
| `GET /api/tracings/scorecard` | `tune` | How often each tracing check agrees with the experts' labels, [`src/scorecard.rs`](src/scorecard.rs): for each letter and lettering version, how many tracings, and each check's `agreed`, `wrong_passes` and `wrong_misses`. Counts only. It scores up to 25 tracings that today's checks haven't scored, and `waiting` says how many are left |
| `GET`, `POST /api/whats-new` | `tune` | What came in since the caller last looked, [`src/whats_new.rs`](src/whats_new.rs): `{"questions":2,"feedback":1,"answers":3,"notes":1}`, the questions and notes with anything new, and of those the new answers and notes themselves (the admin's line); `POST {"opened":"questions"}` (or `"feedback"`) keeps that they opened that view and answers the same |
| `GET`, `POST /api/guardian` | signed in with a verified email, while `GUARDIAN_SIGN_UP` is `on` | The guardian's learners, [`src/guardians.rs`](src/guardians.rs); `POST` answers the adult question, agrees to a changed notice, adds a learner, makes an invite code or accepts one, and the data rights ([`src/guardians/rights.rs`](src/guardians/rights.rs)): a learner's Data page, an export zip, correct, pause, resume, delete a learner or the account; any adult may export and delete their own account |
| `GET`, `POST /api/programs` | signed in with a verified email, while `GUARDIAN_SIGN_UP` is `on`, as an adult who answered the adult question as an educator or a guardian | Programs ([`src/programs.rs`](src/programs.rs), sparkhill decision 0002 item 7): the programs this adult made and the learners whose program they may set (their own, and those shared with them by an educator grant with `programs`); `POST` makes, changes or removes a program, or sets or clears the one this adult set for a learner: the guardians' and each educator's are kept apart |
| `GET`, `POST /api/grants` | signed in with a verified email, while `GUARDIAN_SIGN_UP` is `on` and sharing is on for them: `LEARNER_SHARING` is `on`, or the admin turned the `learner_sharing` flag on for them or for everyone | Grants ([`src/grants.rs`](src/grants.rs), sparkhill decision 0006 item 5, rights phase 3): requests waiting for this guardian, grants on their learners and grants this adult holds; `POST` shares by an expert's email, makes a share or follow link, accepts one, asks from a learner session, approves, declines, renews, revokes, renames whoever holds a share, looks up their current email, or opens a learner shared with them |
| `POST /api/join` | anyone, while `GUARDIAN_SIGN_UP` is `on`, within 10 calls a minute per IP | What kind of invitation a code opens and when it ends, for Blue Eel's `/join` page before sign-in, [`src/guardians/join.rs`](src/guardians/join.rs) (sparkhill decision 0008 item 8); never who made it or for which learner |
| `GET /api/experts/summary` | anyone, within 30 calls a minute per IP (`STATUS_IP_LIMITER`) | Whether experts or the admin are kept waiting ([`src/waiting.rs`](src/waiting.rs), SPRK-030), for the daily check: `{"counted_on":"2026-12-30","question_unanswered_over_14_days":false,"admin_reply_waited_over_7_days":false}`, and never how many, on what or from whom. The hourly run keeps it in one row; a `503` when that is over 4 hours old |
| `POST /api/feedback` | anyone, from Blue Eel's own origin, within 5 calls a minute per IP (`FEEDBACK_LIMITER`) | Send feedback ([`src/help_desk.rs`](src/help_desk.rs), SPRK-011): [`feedback_worker`](../../feedback/worker/README.md)'s `handle_feedback`, tenant `blue_eel`; `202` |
| `POST /api/visit`, `POST /api/crash` | anyone, from Blue Eel's own origin, within 60 calls a minute per IP (`USAGE_IP_LIMITER`) | A page says it opened, or that a signed-in adult's page broke ([`src/usage.rs`](src/usage.rs), [decision 0010](../docs/decisions/0010-count-use-without-tracking.md)): one yes or no, or a page name, a line of code and the version. The `Usage` Durable Object keeps counts only; `202` |
| `GET /api/usage` | `appoint` | The admin's **Usage** page: visitors and visits a day, signed-in adults in 30 days (`null` while `COUNT_ADULTS` is `off`) and crashes, as numbers |
| `POST /api/support`, `/api/support/read`, `/api/support/reply` | anyone, from Blue Eel's own origin, within 5 calls a minute per IP; reading and replying need the link's secret | Ask for help: `handle_support` keeps the question and answers with a private link, `/support/<id>#<secret>`, no email asked |
| `GET /support/<id>` | nothing | The page behind that link, Blue Eel's prerendered `support.html` with its page headers, `no-store` and `noindex` |
| `GET`, `POST /api/manage/feedback`, `/api/manage/support` | `appoint` (the admin), from Blue Eel's own origin | The admin's People's feedback and Support pages, [`feedback_manage`](../../feedback/manage/README.md)'s `handle_staff` |
| `GET`, `POST /api/learner/session` | a guardian's token with a verified email, from Blue Eel's origins, while `GUARDIAN_SIGN_UP` is `on`; or an educator's, with sharing on for them, for a learner a guardian shared with them for `sessions` | A timed learner session, [`src/sessions.rs`](src/sessions.rs): the guardian's learners and the lengths (15, 30, 45 or 60 minutes); `POST` starts one, checks it is still running, or ends it early. With `educator` set, an educator does the same ([`src/sessions/educator.rs`](src/sessions/educator.rs)), and `tried` counts one finished tracing for their own share |

`/api/access/request` records a request with the email from the token's
verified email claim (`auth_sdk_token_check::EMAIL_CLAIM`, never from the
request); a token without one answers `400` with "ask the admin directly"
and records nothing. `POST /api/access/email` answers the admin the email
one person on the Experts page signs in with now.

### Names, labels and emails

Moving off stored emails (standards
[decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md)),
steps 1 and 2 of 3 are done
([`migrations/0038_blue_eel_labels.sql`](migrations/0038_blue_eel_labels.sql)):

- Asking to join, a follow link and accepting a share link take an optional
  name, "What should they call you?". It and the email are on the open
  request alone, whose row goes when it is approved, declined, withdrawn or
  out of time.
- What stays is a **label**: what the admin or a guardian calls them,
  starting from the name, changed any time, never an email. Pages, notices
  and exports show it, and "an expert" or "an educator" without one.
- [`src/lookup.rs`](src/lookup.rs) asks the account service (the `ACCOUNT`
  binding) for an email: **Show current email** for the admin and for a
  guardian (10 an hour, in the learner's history), finding an expert by the
  email a guardian typed (10 wrong ones an hour), and each guardian notice
  as it is sent.
- When the account service can't answer, a notice waits for the next hourly
  run, up to 7 days, and finding an expert and **Show current email** say to
  try again.
- `blue_eel_appointments`, `blue_eel_access_grants` and `blue_eel_adult_seen`
  still have their `email` column. Nothing reads it, and every new row holds
  an empty string there ([`src/access/no_emails.rs`](src/access/no_emails.rs)
  for the roles library's table). Rows from before keep theirs until
  [the column goes](../issues/blue-eel-emails-3-remove.md).
- Closing an account closes its open request to join: keeping the account
  brings back the label and the flags, never the request.

One call has no route: `attention()`, a Workers RPC method
([`src/rpc.rs`](src/rpc.rs)) that only a Worker bound to this one can call.
Pane asks it how many support and access requests wait for the admin
([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
item 8). It answers [`access_admin_area::Attention`](../../access/README.md):
counts and dates, never who asked or what they wrote.

## Data

The experts, requests and history are the `blue_eel_*` tables in Blue
Eel's own `jimhillr-blue-eel` D1 database (binding `DB`; one database per
product, Jim 2026-12-13).
`migrations/0001_blue_eel_access.sql` is `auth_sdk_authz`'s
`Sql::new("blue_eel").migration()`, and a test keeps the two equal.
`migrations/0037_blue_eel_admin_in_app.sql` is its `admin_migration()`:
triggers that stop any change that would leave no admin. So the only
admin's row stays when they delete their account, names nobody once it is
erased, and lets nobody in ([`src/closing.rs`](src/closing.rs)). The
deploy finds or creates the database within the free D1 budget, applies
`migrations/` and deploys with its ID
([`cloudflare-worker-assets.toml`](../../standards/tasks/cloudflare-worker-assets.toml)).
It moves out with the Cloudflare account ([isolation](../docs/isolation.md)).

The experts' notes on the letters are three more tables there, through
[`product_db`](../../product_db/README.md) (decision 0021): declared in
[`src/feedback/tables.rs`](src/feedback/tables.rs), queried without raw
SQL and charged to Blue Eel's daily row budget.
`migrations/0002_blue_eel_feedback.sql` makes them, plus the
triggers that keep `blue_eel_feedback_history` append-only, and a test
keeps the tables equal to the migrations.

- `blue_eel_feedback`: one note on one letter at one lettering version
  (the version's key, `v2`, and whether it was aligned), its tags, text,
  author (Auth0 subject and the display name the app sent), state (`open`,
  `taken_up`, `done` with `done_in`) and the "don't copy to the repo" box.
  A version never changes once made and the app bundles every one, so a
  note keeps no copy of the letter's paths (plan section 3).
  `migrations/0020_blue_eel_practice_notes.sql` adds `kind` (`letter` or
  `practice`) and `practice`, the setup a note on the practice was
  written with: the lab's choices, the letter or course word on screen,
  the width band and touch, pen or mouse, as JSON. An answer to a question
  keeps the same setup when it was written on a practice page.
- `blue_eel_feedback_replies`: replies, oldest first.
- `blue_eel_feedback_history`: every add, reply and state change, with who
  made it.

The experts' answers to Blue Eel's questions (expert feedback phase 1,
[`src/questions.rs`](src/questions.rs)) are three more:
`migrations/0016_blue_eel_expert_questions.sql` is
[`src/questions/tables.rs`](src/questions/tables.rs)'s tables, with the
column 0020 adds. The
questions themselves are not kept here: they are compiled in from
[`../docs/expert-questions.toml`](../docs/expert-questions.toml), so a
new one is a reviewed change.

- `blue_eel_question_answers`: one answer to one question (by its id),
  with the choice picked, the words, and the author (Auth0 subject and
  display name).
- `blue_eel_question_replies`: replies to an answer, oldest first.
- `blue_eel_question_outcomes`: a closed question's outcome in the
  admin's words; no row means open, and reopening deletes it.

Every answer, reply, close and reopen is also a row in
`blue_eel_feedback_history` (append-only), under `question:<id>` or
`answer:<id>`.

What's new (expert feedback phase 3, [`src/whats_new.rs`](src/whats_new.rs))
is one more, from `migrations/0024_blue_eel_expert_opened.sql`:

- `blue_eel_expert_opened`: one row an account and view (`questions` or
  `feedback`), written over at each opening: when they last opened it, the
  opening before that visit (what the lists mark from; opening again
  within 30 minutes is the same visit) and, for Questions, when they first
  saw each question. Removing the expert, or
  closing their account, deletes their rows.

The help desk's tables (feedback, support requests and their replies) are
`feedback_worker`'s own, created by
`migrations/0025_blue_eel_help_desk.sql`, which a test keeps equal to
`feedback_worker`'s migrations. `migrations/0034_blue_eel_waiting.sql` adds
`feedback_seen`, when the admin last opened People's feedback (never who),
and `blue_eel_waiting`, the hourly run's one row for
`/api/experts/summary`. The daily cron sweeps support requests
past their retention (`sweep_support`) and feedback sent over 2 years ago
(`sweep_feedback`, PRIV-307).

The experts' uploaded tracings (management app phase 5,
[`src/tracings.rs`](src/tracings.rs)) are two more:
`migrations/0006_blue_eel_tracings.sql` is
[`src/tracings/tables.rs`](src/tracings/tables.rs)'s `migration()`.

- `blue_eel_tracings`: one tracing an expert uploaded on `/api/tracings`,
  keyed by the SHA-256 of the file, with its lettering version key and
  aligned flag, letters, technique, label and reason, the file itself
  rewritten from its checked fields (one line of
  `../tracing/tracings/*.jsonl`), the uploader's Auth0 subject, and its
  state (`new`). Tracings stay here and are never copied to the repo
  (Jim, 2026-12-15).
- `blue_eel_tracings_history`: every upload, with
  who made it.

A file is kept only if it is exactly `sparkhill_tracing`'s labeled
format, at most 64 KB, with no other field and no text in its recording
(`src/tracings/check.rs`); an upload takes at most 20 files.

`migrations/0027_blue_eel_tracing_scores.sql` adds what the checks said
([`src/scorecard/tables.rs`](src/scorecard/tables.rs)):

- `blue_eel_tracing_scores`: for each uploaded tracing, whether `points`
  and `curves` passed it and the version of the checks that said so
  (`sparkhill_tracing::agreement::CHECKS`). An upload is scored in the
  same transaction; when the checks change, reads of
  `/api/tracings/scorecard` score the kept ones again, 25 at a time.
  Deleting a tracing deletes its score.

The routes are tested natively in `src/feedback/tests.rs` on SQLite (the
engine D1 runs) with the same `product_db` statements, and
`tests/feedback-wire.json` holds the JSON the app's own copy of the types
must read; `src/tracings/tests.rs` and `tests/tracings-wire.json` do the
same for the tracings.

## Personas

The admin and testers can see Blue Eel as a guardian, a learner, a
domain expert or an educator ([`src/persona.rs`](src/persona.rs),
`auth_sdk` decision 0007). A persona acts as the tester's own sample
account, `sample|<hash of their sub>`, never as them, on a sample family
loaded fresh each time it starts ([`src/persona/sample.rs`](src/persona/sample.rs)).
The domain expert also gets three sample notes and three labeled tracings,
and the educator three sample students. As experts share their notes,
one tester's sample notes show to another tester's domain expert too.
Every table a persona reaches has a `sample` column
(`migrations/0022_blue_eel_personas.sql`, and each table's own migration
since), and every query on them goes through
`product_db::Scope`: `sample = 1` while a persona is on, `sample = 0` for
every real session and the crons. A persona can't give or change consent
or grants, or delete the account. What a tester left as a persona goes
when they delete their account, or only what Blue Eel keeps. Tested in
[`src/persona/tests.rs`](src/persona/tests.rs), one test tagged
`@persona:<key>` per persona (PER-006), and against the real Worker under
`wrangler dev` in [`tests/e2e/personas.rs`](tests/e2e/personas.rs).
Threat SPK-T29.

## Agents reading the feedback

An agent reads the experts' feedback through the shared agent read API
([`feedback/README.md`](../../feedback/README.md#agent-access)), never
from D1. `migrations/0026_blue_eel_agent_access.sql` makes its two tables,
`agent_requests` and `agent_grants` (`feedback_worker`'s); the daily sweep
empties them a day after a request was made or a grant ended.

```bash
chores feedback read --product blue-eel \
  --reason "What the experts say about the letter k"
```

It prints the link to give the admin, waits for Approve, then prints the
feedback. A new kind of feedback needs its own view in
[`src/agent/views.rs`](src/agent/views.rs), its name in `CONFIG` and its
words on the page (`../blue_eel/src/experts/agents.rs`).

## Development

```bash
mise run ci        # fmt, clippy (native and wasm), tests, and tests/e2e.rs
mise run deploy    # wrangler deploy, with Blue Eel's built site as the static assets
```

`tests/e2e.rs` builds the Worker with worker-build and runs it under
`wrangler dev` against a stand-in tenant (a JWKS served by the test, with
keys made by `openssl`), the admin's relationship, and a local D1 with
`migrations/` applied and one appointed expert. It checks that only their
correctly signed, unexpired tokens for the right API get a `200`, each
with what they may do, that a signed-in adult nobody appointed gets a
`403`, that only the admin opens the Experts page, and that Blue Eel's
origin is answered while another site's browser is refused.

`mise run perf` runs the load evals (the `api-*-under-load` evals in
[../evals.toml](../evals.toml), PERF-101 to PERF-104): the Worker under oha
on this machine with `wrangler dev --local`, never Cloudflare or Auth0. The
accounts it signs in come from `auth_sdk`'s stand-in tenant
(the `perf` task in [mise.toml](mise.toml)), and
[perf/seed.sql](perf/seed.sql) fills the local D1 with who they are and
more than a year of made-up families, notes and tracings. A new route adds
its eval there, and its rows to the seed. It needs `wrangler` and `oha`; PR
CI runs it when this Worker changes.

## Learners sharing with experts

A guardian shares a learner through a grant they approve (**Grants**
below, [sparkhill decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md)
item 5). [Decision 0005](../docs/decisions/0005-learners-share-with-experts.md)'s
device-keyed sharing, where a tablet held a random key and sent each
tracing with it to `/api/learner/grants`, `/api/learner/tracings` and
the experts' `/api/learners`, was retired on 2026-12-22 with its
per-key and per-IP rate limits; its four tables were dropped by
[`migrations/0011_blue_eel_no_device_sharing.sql`](migrations/0011_blue_eel_no_device_sharing.sql)
(they held nothing: `LEARNER_SHARING` was never on).

A live grant's practice comes from the guardian's learner sessions
instead ([`src/grants/practice.rs`](src/grants/practice.rs)): during a
session Blue Eel `POST`s each finished tracing to `/api/learner/session`
(`{"action":"practice","learner":<ID>,"tracing":...}`, in the shape of
[`src/progress.rs`](src/progress.rs) and
[`tests/progress-wire.json`](tests/progress-wire.json)), with the
guardian's token. The Worker keeps it only for the live grants on that
learner that carry `progress` (tries and passes per letter or word,
`blue_eel_grant_letters`) or `drawings` (the newest 3 of each,
`blue_eel_grant_drawings`), approved under learner notice 8 or later,
and only while `LEARNER_SHARING` is on; Start and Check answer
`shares` so Blue Eel sends nothing when no grant keeps it, and
`drawings` so it leaves the tracing's `recording` out when none carries
`drawings`. Each grant's
rows start when it goes live
([`migrations/0013_blue_eel_grant_practice.sql`](migrations/0013_blue_eel_grant_practice.sql)).
The grantee sees them in the answer to `open`; the guardian on the Data
page and in the export (each drawing also as an SVG file); they go with
the grant, the learner, the approving guardian leaving, the grantee's
account, and in [`restore/replay-deletes.sql`](restore/replay-deletes.sql).

## Guardians and their learners

[sparkhill decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md),
phase 1 of the
[plan](../docs/plans/2026-12-guardian-learner-expert-rights.md): learners
are profiles a guardian owns, never accounts.
[`src/guardians.rs`](src/guardians.rs) keeps five tables
([`migrations/0004_blue_eel_guardians.sql`](migrations/0004_blue_eel_guardians.sql),
then [`0005_blue_eel_no_devices.sql`](migrations/0005_blue_eel_no_devices.sql),
from [`src/guardians/tables.rs`](src/guardians/tables.rs)):

- **The adult question.** Every adult answers a neutral year-of-birth
  question before acting as a guardian or educator. Only a year at least
  19 years back confirms an adult. Any other gets a 403 and nothing is
  written: Blue Eel asks before sign-up and turns someone too young away
  itself (`../blue_eel/src/components/age.rs`), so this check is the
  second. The year itself is never kept.
  It is asked once: `confirm_adult` for a second role needs no
  `birth_year`, and one sent anyway can refuse that role but never takes
  the first one away.
- **The notice they agreed to.** `blue_eel_adults.notice` is the learner
  notice's version. When the committed notice is newer,
  [`src/agreements.rs`](src/agreements.rs) answers 409 to anything that
  would keep or share more (a learner, an invitation, a session, a share or a
  program) until they send `agree_notice`; reading, exporting,
  correcting, pausing, revoking and deleting never wait
  ([AGR rules](../../standards/docs/agreements.md)). The expert agreement
  works the same way on notes, answers and tracings, with a 403.
- **Learners.** A confirmed guardian adds up to 10 learners (a nickname and
  one of Blue Eel's pictures, nothing else; unknown fields are refused)
  and invites one more guardian with equal rights by a 14-day code, which
  Blue Eel hands over as a `/join` link, its QR code and the short code.
  `/api/join` says only what kind of invitation a code opens, with no
  sign-in. An account may type 5 wrong codes an hour when accepting; the
  sixth try, right or not, answers a 429 (the tries are
  `invite_code_wrong` rows in the history).
- **No devices.** Nothing is paired, keyed or locked to a tablet
  (decision 0006 item 4, amended 2026-12-13): a learner practices with
  their profile only in a timed session a signed-in guardian starts in
  Blue Eel. Migration 0005 dropped the pairing table PR 1564 made.
- **Learner sessions.** [`src/sessions.rs`](src/sessions.rs): a guardian
  signed in to Blue Eel on the tablet picks a length (at most an hour, the
  token's lifetime) and the learner taps their picture. Starting writes
  `learner_session_started` (detail `ends <seconds>`) to the history, and
  ending early writes `learner_session_ended`; nothing else is kept.
  `sessions::check` is what every later learner call asks first: the
  caller is one of the learner's guardians and their session has neither
  ended nor run out of time. A non-guardian gets the same 404 as a
  learner who doesn't exist, and a call after the end a 403.
- **Data rights** ([`src/guardians/rights.rs`](src/guardians/rights.rs),
  decision 0006 item 7, rights phase 2). Every guardian of a learner can,
  with no request to anyone: read their Data page (everything kept, the
  other adults named only as "another guardian"), export it as a zip of
  JSON (the Worker builds it, stored entries, [`src/guardians/zip.rs`](src/guardians/zip.rs),
  sent as base64 in JSON), correct the nickname and picture, pause and
  resume (the `paused` column,
  [`migrations/0008_blue_eel_data_rights.sql`](migrations/0008_blue_eel_data_rights.sql):
  no session starts or goes on), delete the learner (one batch; their
  session stops at once), or delete only what Blue Eel keeps about them
  (learners they alone look after go; a learner with another guardian
  stays; an expert's notes, answers, tracings and appointment go too, and
  what a tester left as a persona), at once. Every adult, an educator or
  expert too, can export and delete their account:
  [`src/closing/copy.rs`](src/closing/copy.rs) adds everything of their own
  that a delete takes, except a tester's sample rows, and a test fails when
  a new table isn't in it. Exports, the account's too, are in the history.
  After a D1 restore,
  [`restore/README.md`](restore/README.md) replays the deletes and pauses
  from the history before the Worker serves again.
- **Delete my account** ([`src/closing.rs`](src/closing.rs), risk decision
  0004, [`migrations/0023_blue_eel_account_undo.sql`](migrations/0023_blue_eel_account_undo.sql)),
  for guardians, educators and experts alike. The account service says
  when an account closes, opens again or is erased. Closing erases what is
  a child's at once (learners only they look after, every share they
  approved or were given) and hides the
  adult's own rows (`product_db` soft delete, the tables in
  [`src/closing/tables.rs`](src/closing/tables.rs)); `auth_sdk`'s
  appointment, request and flag rows, which can't be hidden, wait in
  `blue_eel_parked_access`. **Keep my account** puts both back; day 90 or
  **Erase now instead** erases them. An account that held only its own
  learners has nothing to hide, so its rows go at once. While an account
  is closed every signed-in call answers 403, read from
  `product_db_deletions` once a call.
- **Grants** ([`src/grants.rs`](src/grants.rs), decision 0006 item 5,
  rights phase 3,
  [`migrations/0009_blue_eel_grants.sql`](migrations/0009_blue_eel_grants.sql)).
  A guardian shares a learner with an appointed expert (by the email they
  sign in with now) or an
  educator (by a share link), or approves an expert's or educator's
  follow link, or a request Blue Eel's Share panel made during their
  learner session. Every approval checks `consent.toml` lets a signed
  consent form reach level 2 and names the notice version, and then the
  grant **waits for the signed form**: the expert or educator downloads
  the consent form in Blue Eel, has the guardian sign it, and uploads it
  ([`src/grants/forms.rs`](src/grants/forms.rs),
  [`migrations/0010_blue_eel_consent_forms.sql`](migrations/0010_blue_eel_consent_forms.sql)).
  Only then does the grant go live and the learner's consent level
  become 2. The form (a PDF, JPEG or PNG up to 1 MB) is kept as
  uploaded, like the rest of Blue Eel's data (secrets decision 0005,
  [`migrations/0021_blue_eel_consent_forms_plain.sql`](migrations/0021_blue_eel_consent_forms_plain.sql)),
  and no route answers it. Its row and the history's
  `grant_form_confirmed` event both record what it is: the guardian,
  method, wording version, type, size and SHA-256. The form goes with
  its grant, the learner, a leaving guardian and a deleted account, and
  the restore replay deletes it again. An expert's grant lasts 90 days, an
  educator's until the next 31 July, never past a year; requests and
  links end after 14 days and work once. An expert receives and opens a
  grant only while they `tune` and accepted the agreement, and the
  admin's removing them deletes what they hold. Each open is in the
  history. Grants join the Data page, the delete batch (a learner's, a
  leaving guardian's, an account's) and the restore replay. The route
  answers 503 while `LEARNER_SHARING` is `off`.
- **History.** Every change goes into `blue_eel_learner_history`, which
  triggers keep append-only for three years. It holds IDs and event names,
  never a nickname, an email or a year.
- **Retention and guardian emails** ([`src/retention.rs`](src/retention.rs),
  decision 0006 item 8, rights phase 4,
  [`migrations/0014_blue_eel_retention.sql`](migrations/0014_blue_eel_retention.sql)).
  One hourly Cron Trigger in [`wrangler.toml`](wrangler.toml) runs the
  Worker's `scheduled` handler. In the 03:07 UTC run the sweep deletes requests and
  links past their 14 days, grants past their end with their signed forms,
  expired invite codes and history past three years, each with a history
  row (`grant_request_dropped`, `grant_expired`). The experts' logs
  (`blue_eel_access_history`, `blue_eel_flag_history`,
  `blue_eel_feedback_history` and `blue_eel_tracings_history`) end after
  three years too; `blue_eel_history_starts` keeps the hash each of the
  first two goes on from
  ([`migrations/0033_blue_eel_experts_logs_end.sql`](migrations/0033_blue_eel_experts_logs_end.sql)). It queues
  the email the token verified, after a guardian route call or `/api/me`,
  which every sign-in asks (for a persona there, the tester's own account),
  or a learner session started. Grant changes and
  a learner's delete queue an email to the learner's other guardians in
  their own batch (a request waiting goes to every guardian). Every run, while
  `GUARDIAN_MAIL` is `on`, the Worker sends what waits through Cloudflare
  Email Service (the `GUARDIAN_MAIL_SENDER` binding, from
  `blue-eel@jimhillr.com`), at most 20 a run and 60 a day, and deletes each
  row; unsent mail goes after 7 days. Every step deletes a bounded batch
  inside the day's row budget, and a step that meets it leaves the rest for
  tomorrow. Try a run locally with `wrangler dev --test-scheduled` and
  `curl "http://localhost:8787/__scheduled?cron=7+*+*+*+*"` (the sweep
  runs only in the 03:00 UTC hour).
- **An account nobody opens** ([`src/retention/unopened.rs`](src/retention/unopened.rs),
  decision 0006 item 8, Jim, 2026-12-30,
  [`migrations/0036_blue_eel_nobody_opens.sql`](migrations/0036_blue_eel_nobody_opens.sql)).
  The same daily sweep queues an email to a guardian whose account nobody
  opened for 1,004 days, and deletes the account at 1,096 (three years),
  at least 92 days after that email, as their own **Delete only my Blue Eel
  data** would (`account_deleted`, detail `not opened for three years`).
  Opened is the later of `seen_at` and `opened_at` in
  `blue_eel_adult_seen`; an educator's session with a learner only that
  guardian looks after counts too. For accounts from before the rule it
  starts the day migration 0036 ran. `warned_at` is written only once the
  email was accepted for sending, and opening the account puts it back to
  0, so while `GUARDIAN_MAIL` is off nobody is deleted. If a warned
  guardian's sign-in can't be kept, `/api/me` answers 503 rather than say
  all is well. Never deleted by it: a guardian with no email on file,
  somebody the admin appointed, an account in its 90 days to undo, and an
  account whose learner's other guardian has those 90 days running.
  Someone who looks after nobody loses only their `blue_eel_adult_seen`
  row, after 1,004 days. The sweep's log line counts `warned` and
  `unopened` (deleted, failed).
- **An educator's own program and practice** (decision 0006 item 10,
  [`migrations/0032_blue_eel_one_to_one.sql`](migrations/0032_blue_eel_one_to_one.sql),
  which also deleted what the school pages before it kept). There are no
  schools and no classes: a guardian shares one learner with one educator
  by the same grant as any share, for `progress`, `drawings`, `programs`
  and `sessions`, the last two for educators only. A learner may have
  several educators and an educator many learners. The program an educator
  sets is a row of their grant (`blue_eel_grant_programs`), so it never
  replaces another educator's or the guardians' (`blue_eel_learner_programs`),
  and goes with the grant.
- **An educator's session** ([`src/sessions/educator.rs`](src/sessions/educator.rs),
  decision 0002 item 4). An educator with a live grant that carries
  `sessions` starts a timed session for the learner on
  `/api/learner/session` with `educator` set, unless a guardian paused
  them. It has its own history events (`educator_session_started`,
  `educator_session_ended`), so it never stands for a guardian's session,
  or the other way round. Each finished tracing is one `tried` action: a
  letter or word and whether it passed. It has no field for a drawing, and
  one sent anyway is refused. The try is counted in the educator's own
  grant (`blue_eel_grant_letters`) and no other.

Codes and learner IDs come from the runtime's `crypto.getRandomValues`;
only codes' SHA-256 are kept. Sign-up needs three things: `GUARDIAN_SIGN_UP`
`on` in [`wrangler.toml`](wrangler.toml), and in
[`../authz/consent.toml`](../authz/consent.toml) `reviewed = true` (or
`open_while_review_pending = true`) and the request's `CF-IPCountry`
listed. All three hold since Jim, 2026-12-14 ("We can deploy without
lawyer review"), for the United States and level 0 only: levels 1 and 2
still need `reviewed` and the methods the lawyer review (HUM-EQXE) names. Every column is named in the learner notice,
[`../docs/privacy/learner-notice.toml`](../docs/privacy/learner-notice.toml),
and a test fails when one isn't.

## Status, limits and headers

- **Status paths** ([deploy decision 0002](../../deploy/docs/decisions/0002-status-endpoints.md),
  [`src/status.rs`](src/status.rs)): `/livez`, `/readyz`, `/startupz` and
  `/healthz` say `live` or `degraded` and never why
  ([security rule 12](../../standards/docs/security.md#rules)); the Worker's
  logs name the check that failed. The cacheable `/infoz` comes from the
  deploy's `DEPLOY_*` vars.
  `/readyz` and `/healthz` check the Auth0 config, the rate limit
  bindings and a one-row D1 read that also says whether there is an admin,
  never who (cached 30 seconds). `run_worker_first`
  lists them so the static assets never answer. `/api/health` stays as
  the legacy alias of `/livez`.
- **Rate limits** ([`src/guard.rs`](src/guard.rs), threat SPK-T16): 120
  calls a minute per IP on every route that needs a signed-in adult,
  before the token is read, and 30 a minute on the status paths. `/api/join`
  has its own, 10 a minute per IP.
- **Headers:** every answer carries a CSP of `default-src 'none'` with
  `frame-ancestors 'none'`, `nosniff`, `no-referrer`, `X-Frame-Options:
  DENY` and HSTS.
- **API categories:** every endpoint is `site-only` in
  [`../docs/api.toml`](../docs/api.toml)
  ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)).
  It answers on Blue Eel's API host, `api.blue-eel.jimhillr.com`.
