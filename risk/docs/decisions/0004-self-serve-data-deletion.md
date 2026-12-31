# 0004. Every privacy promise is a feature: self-serve deletion, 90 days to undo, then erased

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-23
- Asked by: Jim, 2026-12-23: "We should also make sure we have software
  standards in place for any promises we make in privacy. If someone can
  ask us to delete their data (which I think we should), we should have
  standards to do so. Ideally, we just automatically reply to them with
  instructions on how to delete their data within the app. I don't want
  manual processes, but rather a way to delete your data and/or your
  account via the app. If it is one click to create an account, it should
  be one click to remove it. Then our deletion practices would be
  something like, soft delete for 90 days, then full delete after that."
  And, on mail to `privacy@`: "I don't really want things going to my
  personal email since I would mostly ignore it in that context. I think
  logging it to a long term storage and surfacing it in pane as a human
  task is the way to go."
- Builds on: [user trust comes first](../../../standards/docs/user-trust.md),
  [design_system decision 0001](../../../design_system/docs/decisions/0001-privacy-and-consent.md)
  (the standard privacy policy and each app's `docs/privacy.toml`),
  [standards decision 0027](../../../standards/docs/decisions/0027-one-jimhillr-account.md)
  (one jimhillr account across products),
  [standards decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (one D1 database per product through `product_db`),
  [sparkhill decision 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
  (Blue Eel's data rights, already self-serve) and
  [reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)
  (backups).
- Domain: risk (end users' privacy, data and security). Owner:
  `risk-reviewer` (Jim). The rules are in
  [standards/docs/privacy-promises.md](../../../standards/docs/privacy-promises.md)
  (PRIV rules).

## Context

The standard [privacy policy](../../../design_system/docs/privacy/policy.md)
promises that anyone can see, correct and delete what we hold, and that
we answer within 30 days. Today that promise is kept by Jim reading mail
to `privacy@jimhillr.com` and doing the work by hand, except in Blue
Eel, whose guardians already export, correct and delete with no request
to anyone (sparkhill decision 0006, rights phase 2). Nothing checks that
a promise on a privacy page has a feature behind it, and nothing says
what "deleted" means: Blue Eel erases at once, other products have no
delete at all, and backups (reliability decision 0004) keep weekly
copies for a year.

A promise that depends on a person reading mail is broken the first
week nobody does. So every promise becomes software, checked like any
other requirement.

## Decision

### 1. Every privacy promise names the feature that keeps it

Each sentence on a privacy page or notice that promises users something
(you can delete, you can export, we keep it N days, we never send X) is
backed by a feature, a sweep or a check, named in the app's
`docs/privacy.toml`. A promise with no feature behind it is not shown
(PRIV-101). `chores privacy check` holds this (PRIV-102).

### 2. Delete is as easy as sign-up

- **Delete my account.** Every product with sign-in shows **Delete my
  account** on its account page and under **Privacy choices**. It is one
  button and one confirm screen that says what goes and when, with no
  form to fill, no reason asked, no email round trip and no person in
  the loop (PRIV-201). If the sign-in is more than an hour old, the person
  signs in again first, so a borrowed open tablet can't delete someone.
- **The jimhillr account goes everywhere at once.** One jimhillr account
  signs in to every product (decision 0027), so deleting it from any
  product deletes that person's data in every product and then the
  account itself. A product registers a delete handler with `auth_sdk`;
  the account is not erased until every product has answered (PRIV-202).
- **Delete my data here.** A person can also delete what one product
  holds and keep their jimhillr account for the others (PRIV-203).
- **Browser-only data.** A product that keeps things only in the browser
  shows **Delete this site's data on this device** under **Privacy
  choices**, which clears every key its `privacy.toml` lists (PRIV-204).
- **Export before you go.** Where a product holds data on our side, the
  confirm screen offers the export first (PRIV-205).

### 3. Soft delete for 90 days, then erased

- **Day 0, deleted.** The request is done at once from the person's
  point of view: they are signed out everywhere, their data is no longer
  served to anyone (themselves, other users, experts, admins, exports
  and reports), no mail goes to them except one confirmation, and the
  account can't sign in except to undo (PRIV-301).
- **Days 0 to 90, undo.** Signing in again within 90 days shows one
  screen, **Keep my account**, which restores everything. Nothing else
  works until they choose (PRIV-302). The confirm screen also offers
  **Erase now instead**, which skips the wait and goes to the next
  sweep, so nobody has to wait 90 days to be forgotten.
- **Day 90, erased.** A daily sweep erases every row, file and vendor
  record (the Auth0 user last) for accounts past 90 days, in bounded
  batches inside the free limits (PRIV-303). `product_db` gives every
  product the soft-delete column, the filters and the sweep, so no
  product writes its own.
- **What is kept after erasure** is only what the law requires or what
  protects other users, each listed under `[[kept_after_delete]]` in
  `privacy.toml` and shown on the privacy page: payment records in the
  financial ledger (no more than the law requires, with no product
  data), and a deletion record holding a random ID, the product, the
  dates and a SHA-256 of the account ID (so a restore can find and erase
  the rows again; amended 2026-12-23 with `product_db` soft delete),
  never a name or email, kept until the last backup that could
  hold the data has expired (PRIV-304).
- **Children's profiles erase at once.** A guardian deleting a learner,
  or an account whose only data is children's, has no undo window: the
  next sweep erases it, as Blue Eel does today (PRIV-305). This is the
  safer default for children (COPPA lets a parent require deletion);
  question 2 asks Jim to confirm it.
- **Accounts nobody uses** are warned at 21 months and deleted at 24
  months, the same way as **Delete my account** (PRIV-306). Blue Eel
  does it for a family's account at three years (Jim, 2026-12-30).

### 4. Backups never bring deleted data back

- Nightly exports skip rows already soft-deleted (PRIV-401).
- Every restore replays the deletion records before the product serves
  again, as Blue Eel's `restore/replay-deletes.sql` does (PRIV-402).
- Locked backups age out on their own schedule. The privacy page states
  the longest time a copy can sit in a locked backup, which nobody can
  open except to restore, and a restore deletes it again (PRIV-403).

### 5. Mail to `privacy@` gets an answer, not a person

Mail to `privacy@jimhillr.com` never forwards to a personal inbox. An
Email Worker answers at once with how to see, export and delete data in
each product, stores the request in long-term storage, and shows it in
pane as a human task, so a request the app can't serve (someone with no
account, a legal question) is still answered within 30 days (PRIV-501).
The thread "Route privacy email for the privacy page" builds it; this
decision only sets the rule.

## Consequences

- Each product with sign-in gets a to-do to add the buttons; Blue Eel
  already has most of it and moves its adult accounts to the 90-day
  window.
- `product_db` grows soft-delete support, which every product then uses
  instead of hand-written deletes.
- The privacy policy's "Your rights" paragraph changes in this PR to
  point at the buttons and say 90 days.
- The to-dos are, in order:
  [product_db soft delete and sweep](../../../product_db/docs/user/README.md#soft-delete) (done),
  [auth_sdk Delete my account](../../../auth_sdk/docs/user/README.md#how-to-add-delete-my-account-to-an-app) (done),
  [Blue Eel 90-day undo](../../../sparkhill/docs/user/blue-eel.md#how-to-delete-your-account-or-keep-it-after-all) (done),
  [feedback deletes with the account](../../../feedback/issues/delete-with-the-account.md),
  [backups honor deletes](../../../reliability/docs/issues/backups-honor-deletes.md),
  [browser data button](../../../design_system/issues/delete-this-device-data.md)
  and [`chores privacy check`](../../../chores/issues/privacy-promises-check.md).

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | about 35 (4 with sign-in or server-side personal data) | $0. The sweep is one daily run in each product Worker's existing cron. | D1 rows written a day (10,000 of our 100,000 budget per product): a delete is a few rows per table | This PR, then about 7 to-dos of half a day to a day each |
| 5x | about 175 | $0 | Same; deletes stay a small share of writes | One handler per new product, from the `auth_sdk` template |
| 100x | about 3,500 | $0 for the sweep. Auth0 Management API rate limits on Free (to be checked) may need deletes queued over several days, still inside 90 days. | Auth0 Management API calls a second | Same per product |

## Downsides

- Holding data for 90 days after someone asks to delete it runs past
  GDPR's one-month deadline and CCPA's 45 days for people in the EU and
  California, unless the policy and confirm screen make the undo window
  something they choose. See question 1.
- Every query in a product must leave out soft-deleted rows. `product_db`
  does this by default, but a missed filter would show data the person
  thinks is gone; the check and tests have to cover it.
- A deleted account's email stays taken in Auth0 for 90 days, so the
  person can't sign up fresh with it in that time (they can undo
  instead).

## Questions for Jim

1. Accept 90 days as the undo window? GDPR asks for erasure "without
   undue delay" and an answer within one month, and CCPA allows 45 days
   ([ICO guidance](https://ico.org.uk/for-organisations/guide-to-dp/guide-to-the-uk-gdpr/individual-rights/right-to-erasure)).
   Holding data 90 days is common as a grace period only when people
   are told and can skip it. The safer choice is 30 days; the decision
   uses 90 because Jim asked for it, and adds an **Erase now instead**
   link on the confirm screen so nobody has to wait.
2. Accept that children's profiles erase at once, with no undo window?
