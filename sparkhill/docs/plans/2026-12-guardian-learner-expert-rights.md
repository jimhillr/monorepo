# Plan: guardian, learner and expert rights in Blue Eel

- Status: accepted (2026-12-13): Jim chose "Approve with recommendations"
  on a decision card, answering all three questions below as recommended;
  with
  [sparkhill decision 0006](../decisions/0006-guardian-learner-expert-rights.md)
- Asked for by Jim, 2026-12-13: "We need to build out the entire guardian
  to learner to expert permission, approval and data rights design", "the
  guardian should be able to have multiple learners under them and then
  those learners can also be assigned to experts and to educators", and
  "Besides learners all other roles must be adults."
- Builds on: [decision 0002](../decisions/0002-blue-eel-accounts-and-roles.md),
  [decision 0004](../decisions/0004-learner-setup-links.md), decision 0005
  ([PR 1543](https://github.com/jimhillr/monorepo/pull/1543)),
  [auth_sdk decision 0002](../../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md)
  and its `access_ui` page,
  [`product_db`](../../../product_db/README.md), the verified-email claim
  (PR 1518)
- Replaces the build order in the three `blue-eel-accounts-*` issue files,
  which now point here.

## Summary

Guardians own learners; every expert or educator reaches a learner only
through a grant a guardian approved, for named scopes and a set time;
guardians see, export and delete everything from the management app; all
of it ships off. A lawyer reviews the consent flows; since Jim,
2026-12-14 ("We can deploy without lawyer review"), that review is
pending, not blocking, and guardian sign-up is on at level 0 in the
United States.
Six phases, each an issue file under the epic "Blue Eel learner rights".

## Where things live

One sentence first: everything about learners lives in Blue Eel's own D1
database behind the management Worker, and Blue Eel itself only talks to
that Worker, with the token of a guardian who started a learner session
on the tablet (decision 0006 item 4, amended 2026-12-13: no device keys).

```mermaid
flowchart LR
  accTitle: Where learner data lives
  accDescr: Blue Eel, in a learner session a guardian started, sends progress with the guardian's token to the management Worker. Guardians, experts and educators use the management app, which calls the same Worker with their Auth0 token. The Worker keeps everything in Blue Eel's own D1 database.
  app["Blue Eel (learner session)"]
  manage["Management app (adults)"]
  auth0["Auth0 (who an adult is)"]
  worker["Management Worker (checks every call)"]
  db["D1 jimhillr-blue-eel"]
  files["Repo: schema.zed, consent.toml, learner-notice.toml"]
  app -->|"guardian token + learner ID"| worker
  manage -->|"Auth0 token"| worker
  manage -->|"sign in"| auth0
  worker --> db
  files -->|"deployed with"| worker
```

New tables (declared `product_db` tables, one migration per phase):

| Table | Holds |
| --- | --- |
| `blue_eel_learners` | Learner ID, nickname, avatar, consent level, created by |
| `blue_eel_guardians` | Learner ID, guardian `sub`, since |
| `blue_eel_adults` | `sub`, roles confirmed (adult, guardian, educator), notice version, consent method and time |
| `blue_eel_grants` | Learner ID, grantee `sub`, kind, scopes, state, approved by, approved at, expires at |
| `blue_eel_learner_progress` | Learner ID, letter or word, level, tries, passes, last day (from decision 0005's counts) |
| `blue_eel_learner_drawings` | Learner ID, letter or word, lettering version, points, kept until (decision 0005's drawings) |
| `blue_eel_learner_history` | Append-only events (decision 0006 item 9) |

Decision 0005's device key is gone (2026-12-22): its Share panel became a
request during a guardian's learner session (phase 3), so nothing about
learners is keyed to a device.

## How a guardian approves a grant

```mermaid
sequenceDiagram
  accTitle: An expert asks for access and a guardian approves
  accDescr: An expert sends a request link. The guardian signs in, reads what the grant shares and approves. The Worker records the grant and the history, and the expert can then see the learner until the grant expires.
  participant E as "Expert"
  participant G as "Guardian"
  participant W as "Management Worker"
  E->>W: "Make a request link (tune checked)"
  W-->>E: "Link, valid 14 days"
  E->>G: "Sends the link"
  G->>W: "Opens it, signed in, verified email"
  W-->>G: "What this grant shares, for how long"
  G->>W: "Approve for one learner"
  W->>W: "Check consent level meets consent.toml"
  W->>W: "Write grant and history"
  W-->>E: "Learner appears, until expiry"
```

## Phases

| # | Issue file | What | Needs first |
| --- | --- | --- | --- |
| 0 | [Human task](../../../issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md) | A lawyer reviews consent levels, methods, notice, countries, school terms, expert agreement, retention | Nothing; can start now |
| 1 | Done 2026-12-21 (was blue-eel-rights-1-adults-and-learners) | Adult confirmation, guardian accounts, learner profiles, invites, `consent.toml` and `learner-notice.toml`, history table; all behind the `guardian-sign-up` mode, off | auth_sdk access pattern (landed) |
| 2 | Done 2026-12-21 (was blue-eel-rights-2-data-rights) | Data page, export zip, correct, pause, delete learner, delete account, restore replay | Phase 1 |
| 3 | API Worker built 2026-12-21 (`/api/grants`, was blue-eel-rights-3-grants); Blue Eel grant pages built 2026-12-21; the signed consent form built 2026-12-22 (Jim: level 2 = a signed form the grantee uploads; [`forms.rs`](../../blue_eel_manage_worker/src/grants/forms.rs)); device sharing retired 2026-12-22 (the Share panel only asks); practice for grant holders built 2026-12-22 ([`practice.rs`](../../blue_eel_manage_worker/src/grants/practice.rs)) | Requests, approve, decline, renew, expiry, revoke, grantee views logged; decision 0005's Share panel becomes a request; then `LEARNER_SHARING` can turn on | Phases 1 and 2 |
| 4 | Done 2026-12-22 (was blue-eel-rights-4-retention): [`retention.rs`](../../blue_eel_manage_worker/src/retention.rs), guardian emails through Cloudflare Email Service (question 2) | The daily cron: drawings at 12 months, requests at 14 days, inactive guardians at 21 and 24 months (removed 2026-12-27), history at 3 years; guardian emails | Phase 3, plan question 2 |
| 5 | Done 2026-12-22 (was blue-eel-accounts-educators-and-programs): `/api/programs` ([`programs.rs`](../../blue_eel_manage_worker/src/programs.rs)), My class and the educator's first run in Blue Eel | Educator grants with `programs`, programs applied on the device | Phase 3 |
| 6 | API Worker built 2026-12-23 behind the `school_accounts` flag (was blue-eel-accounts-schools): `/api/schools` ([`schools.rs`](../../blue_eel_manage_worker/src/schools.rs)), school notice ([`school-notice.toml`](../privacy/school-notice.toml)), claim codes on `/join`, the 31 August sweep (removed 2026-12-27 for a button that deletes a school year), more than one teacher per school (invite, join, leave; [`educators.rs`](../../blue_eel_manage_worker/src/schools/educators.rs)); Blue Eel's pages built 2026-12-23 ([`schools.rs`](../../blue_eel/src/components/schools.rs)); practice at school and the class's progress built 2026-12-23 ([`practice.rs`](../../blue_eel_manage_worker/src/schools/practice.rs)) | School terms, class learners, guardian claim codes | Phase 5; the legal review's school answer before the flag goes on for everyone |

Turning anything on (a mode for sign-up in a country, `LEARNER_SHARING`)
is a one-line PR labeled `needs-human` that names the legal review's
answer, or, while it is pending, Jim's choice (decision 0006 item 11,
amended 2026-12-14). Each phase updates `sparkhill/docs/threat.toml`, the
user guide and Blue Eel's privacy page before its mode turns on.

## Options considered

The decision's options cover the model. For the plan:

| # | Option | Money now | Verdict |
| --- | --- | --- | --- |
| 1 | **Build phases 1 to 4 off, while the legal review runs; open after it** | $0 build; lawyer one-off | **Recommended**: the review answers files (`consent.toml`, the notice), not code |
| 2 | Wait for the lawyer before building | $0 | Slower: most of the work doesn't depend on the answer |
| 3 | Open level 1 (family only) with email plus before the review | $0 | Not recommended: agents never decide that users' children's data may leave the device (AGENTS.md, user trust first) |

## Cost at scale

"Projects" here are guardians who sign up; learners aren't Auth0 users.
Prices for email are from the
[Auth0 production readiness issue](../../../infra/issues/auth0-production-readiness.md)
card (2026-12-12); legal fees are a rough range, unverified.

| Scale | Guardians, learners | Money a month | One-off | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- | --- |
| Now | 0, all off | $0 | Lawyer review of a children's privacy flow, roughly $2,000 to $10,000 (unverified; Jim chooses the lawyer and scope) | None near | About 6 sessions for phases 1 to 4, about 3 more for 5 and 6 |
| 5x | ~50 guardians, ~100 learners | $0 (Resend free, 100 emails a day) or $5 (Cloudflare Email Sending) | None | Auth0 built-in email is "testing only", 10 a minute; `product_db` 10,000 rows a day | Support minutes a week |
| 100x | ~1,000 guardians, ~2,500 learners | $5 (Cloudflare Email Sending, 3,000 a month included, then $0.35 per 1,000); identity checks, if the lawyer requires them, at a per-check fee (unverified) | None | D1 free 5 GB (~2.5 GB with drawings); the row budget needs raising | One PR to raise budgets |

## Downsides

- The lawyer's answer can add a vendor (identity or card checks) and a
  decision of its own, and can narrow which countries open.
- Six phases touch the same Worker; they run one at a time, not in
  parallel, to avoid conflicts in `blue_eel_manage_worker/src/`.
- Guardian emails need a sender before phase 4; until then expiry ends
  grants silently, which is safe but unfriendly.
- Deleting is immediate in D1 but not in Time Travel or backups; the
  notice must say so, and the restore runbook must replay deletes.

## Questions for Jim

Answered (Jim, 2026-12-13, "Approve with recommendations"): yes to a
lawyer and the United States first, Cloudflare Email Sending when phase 4
starts, and `LEARNER_SHARING` stays off until phase 3.

1. Engage a lawyer for the children's privacy review (the human task),
   and in which countries to open first. Recommended: yes, United States
   first.
2. Which sender for guardian emails: Cloudflare Email Sending ($5 a
   month through Workers Paid, 3,000 included), Resend (free to 3,000 a
   month and 100 a day, a new vendor needing sign-off), or Auth0's
   built-in only (free, testing-only, can't send our own notices).
   Recommended: Cloudflare Email Sending when phase 4 starts. Built that
   way 2026-12-22, from `blue-eel@jimhillr.com`, the sender Jim picked for
   sign-in email on 2026-12-15.
3. Keep decision 0005's `LEARNER_SHARING` off until guardian grants
   (phase 3) land, rather than turning it on with the device tick box.
   Recommended: yes.
