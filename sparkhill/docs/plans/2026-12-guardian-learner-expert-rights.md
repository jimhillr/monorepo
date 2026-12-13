history table; all behind the `guardian-sign-up` mode (`GUARDIAN_SIGN_UP` in the Worker's `wrangler.toml`), off. Worker side built (migration 0004, which adds `blue_eel_learner_codes` for one-time pairing and invite codes); the app pages and Blue Eel's pairing remain |# Plan: guardian, learner and expert rights in Blue Eel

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
of it ships off and opens only after a lawyer reviews the consent flows.
Six phases, each an issue file under the epic "Blue Eel learner rights".

## Where things live

One sentence first: everything about learners lives in Blue Eel's own D1
database behind the management Worker, and Blue Eel itself only talks to
that Worker with a learner key.

```mermaid
flowchart LR
  accTitle: Where learner data lives
  accDescr: Blue Eel on a paired device sends progress with a learner key to the management Worker. Guardians, experts and educators use the management app, which calls the same Worker with their Auth0 token. The Worker keeps everything in Blue Eel's own D1 database.
  app["Blue Eel (learner's device)"]
  manage["Management app (adults)"]
  auth0["Auth0 (who an adult is)"]
  worker["Management Worker (checks every call)"]
  db["D1 jimhillr-blue-eel"]
  files["Repo: schema.zed, consent.toml, learner-notice.toml"]
  app -->|"learner key"| worker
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
| `blue_eel_learner_devices` | Learner ID, SHA-256 of the learner key, device name, paired by, last seen day |
| `blue_eel_grants` | Learner ID, grantee `sub`, kind, scopes, state, approved by, approved at, expires at |
| `blue_eel_learner_progress` | Learner ID, letter or word, level, tries, passes, last day (from decision 0005's counts) |
| `blue_eel_learner_drawings` | Learner ID, letter or word, lettering version, points, kept until (decision 0005's drawings) |
| `blue_eel_learner_history` | Append-only events (decision 0006 item 9) |

Decision 0005's `learner_id` (SHA-256 of the device key) becomes a row
in `blue_eel_learner_devices`, so a device that already shares can be
claimed by a guardian without losing anything.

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
| 1 | [blue-eel-rights-1-adults-and-learners](../../issues/blue-eel-rights-1-adults-and-learners.md) | Adult confirmation, guardian accounts, learner profiles, device pairing (claims decision 0005 keys), `consent.toml` and `learner-notice.toml`, history table; all behind the `guardian-sign-up` mode, off | auth_sdk access pattern (landed) |
| 2 | [blue-eel-rights-2-data-rights](../../issues/blue-eel-rights-2-data-rights.md) | Data page, export zip, correct, pause, delete learner, delete account, restore replay | Phase 1 |
| 3 | [blue-eel-rights-3-grants](../../issues/blue-eel-rights-3-grants.md) | Requests, approve, decline, renew, expiry, revoke, grantee views logged; decision 0005's Share panel becomes a request; then `LEARNER_SHARING` can turn on | Phases 1 and 2 |
| 4 | [blue-eel-rights-4-retention](../../issues/blue-eel-rights-4-retention.md) | The daily cron: drawings at 12 months, requests at 14 days, inactive guardians at 21 and 24 months, history at 3 years; guardian emails | Phase 3, plan question 2 |
| 5 | [blue-eel-accounts-educators-and-programs](../../issues/blue-eel-accounts-educators-and-programs.md) | Educator grants with `programs`, programs applied on the device | Phase 3 |
| 6 | [blue-eel-accounts-schools](../../issues/blue-eel-accounts-schools.md) | School terms, class learners, guardian claim codes | Phase 5 and the legal review's school answer |

Turning anything on (a mode for sign-up in a country, `LEARNER_SHARING`)
is a one-line PR that names the legal review's answer, labeled
`needs-human`. Each phase updates `sparkhill/docs/threat.toml`, the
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
   Recommended: Cloudflare Email Sending when phase 4 starts.
3. Keep decision 0005's `LEARNER_SHARING` off until guardian grants
   (phase 3) land, rather than turning it on with the device tick box.
   Recommended: yes.
