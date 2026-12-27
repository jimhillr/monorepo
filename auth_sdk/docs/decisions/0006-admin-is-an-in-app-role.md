# 0006. Admin is an in-app role: bootstrapped once, granted in the app, never fewer than one

- Status: Accepted (Jim chose "Approve as written" in the project thread,
  2026-12-14)
- Decided by: Jim
- Date: 2026-12-14
- Amends: [decision 0002](0002-one-admin-appoints-access-levels.md)
  items 1, 2, 6, 7 and 11 (the admin as the one sealed grant) and
  [decision 0001](0001-roles-in-the-repo-sealed-grants.md) items 3 to 6
  and 9 (sealed grants, keys, the deploy step, the revoke workflow),
  which no app needs once this is built
- Related: [iam decision 0001](../../../iam/docs/decisions/0001-iam-domain.md)
  (every permission change approved in pane), reconciled in item 8;
  [secrets decision 0004](../../../secrets/docs/decisions/0004-mint-and-approve-in-pane.md)
  (every secret write approved in pane);
  [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (one D1 database per product);
  [sparkhill decision 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
  (Blue Eel's admin, experts and adults-only roles)

## Context

Jim, 2026-12-14: "Also id like to revisit our admin design for manage
apps. In general I'd like admin to be a general role any app can have.
Obviously we would always need to bootstrap me as admin, but at some
point we can give someone else admin through the app itself. There
always needs to be one but we shouldn't have to store anything in the
repo once it's bootstrapped."

Today (decision 0002) an app's admin is different from every other level:

| Piece | Where it lives today |
| --- | --- |
| Who the admin is | One sealed file per app, `sparkhill/authz/grants/admin/owner-1.sealed` (Blue Eel is the only app with one) |
| The key that opens it | `sparkhill/authz/recipient.pub` in the repo; the private half as the `SPARKHILL_AUTHZ_OPEN_KEY` forge secret (`sparkhill-authz-key` in `infra/docs/secrets.toml`) |
| How it reaches the app | The shared deploy task (`standards/tasks/cloudflare-worker-assets.toml`) opens every grant into the `AUTHZ_RELATIONSHIPS` Worker secret |
| What enforces "only the admin is sealed" | `chores authz check` AUZ-004, AUZ-006 and AUZ-008 |
| What the app does with it | `auth_sdk_authz::access::Access` treats the admin as fixed: it can't be appointed, changed or removed in the app (`AccessError::IsAdmin`) |

So making a second admin, or handing an app to someone else, is a
sealed-grant PR, a credential approval and a deploy, and every app that
wants an admin needs a key pair minted, a forge secret, a deploy step and
yearly rotation. Cookbook is still on its Auth0 role and has none of this
yet; pane is a dev-plane tool behind Cloudflare Access and is not a
product management app (see Scope).

## Scope

Product management apps that use the shared access pattern: Blue Eel's
manage app now, Cookbook's when it moves (its phase 4), and every later
one. Not pane or any other dev-plane tool: who may open those is a
Cloudflare Access policy on a system we run, declared in `infra` and
approved in pane under iam decision 0001, and stays that way.

## Options

| # | Option | Money now, 5x, 100x | Verdict |
| --- | --- | --- | --- |
| 1 | Keep the admin as a sealed grant in the repo (decision 0002 as written) | $0, $0, $0 | Rejected: Jim's ask; a PR, credential approval and deploy for each admin, and a key, secret and rotation per app |
| 2 | Admin in the app, bootstrapped by the first person to sign in | $0, $0, $0 | Rejected: whoever finds a new app first owns it |
| 3 | **Admin in the app, like any level, bootstrapped once from a short-lived Worker secret written through a pane approval, with a never-fewer-than-one guard in code and in the database** | $0, $0, $0 | **Recommended** |
| 4 | Admin in the app, bootstrapped by a one-time claim code the broker mints and shows Jim once | $0, $0, $0 | Rejected for now: the same safety as 3 with one more thing to build (a code to mint, show and expire) and one more step for Jim |
| 5 | A hosted authorization service holds admins (AuthZed Cloud, Permit.io) | Free tiers now; paid past them (decision 0002 item 10) | Rejected: a new vendor for a handful of rows; they stay the SaaS seats |

## Decision

1. **Admin is a level every app has.** It is stored like any other level:
   a row in the app's own `<tenant>_appointments` table with relation
   `admin`, in the product's own D1 database (decision 0021). The
   library adds it, so an app's `levels.toml` still lists only its own
   levels and never `admin` (AUZ-007 stands); the schema keeps
   `relation admin: user` and `permission appoint = admin` (AUZ-006
   stands). An admin holds every permission the schema gives `admin`.

2. **Admins grant admin in the app.** On the shared People and access
   page an admin can make someone an admin, change an admin to another
   level or remove them, the same way as any level, with these extra
   rules, enforced in `auth_sdk_authz::access`:
   - Only an admin can give or take `admin` (`appoint = admin` already
     says so).
   - The person must already be in the app: holding a level, or with a
     waiting access request carrying their verified email. Nobody types
     an ID.
   - The page asks the acting admin to confirm, naming the person by
     email, and the management API audience already requires
     multi-factor sign-in (decision 0001 item 1).
   - Every admin sees an in-app notice for each admin change (the
     `WaitingNotice` pattern), so a grant can't happen quietly.
   - Product rules still apply on top: Blue Eel's admins must be adults
     who have accepted its agreement (sparkhill decision 0006).

3. **Never fewer than one admin.** Removing or demoting the last admin is
   refused twice over:
   - In code: `Access` returns a new `AccessError::LastAdmin`, and the
     page doesn't offer it.
   - In the database: `BEFORE DELETE` and `BEFORE UPDATE` triggers on
     `<tenant>_appointments` abort any change that would leave no row
     with relation `admin`, so a bug or a hand-written query through a
     deploy token can't do it either.
   An admin can step down only once another admin exists.

4. **Bootstrap once, from a short-lived Worker secret, never from the
   repo.** An app with no admin row reads the Worker secret
   `AUTHZ_BOOTSTRAP_ADMIN`, which holds one verified email:
   - It is written only through the secrets broker, after Jim approves
     it with a passkey in pane (secrets decision 0004). Until the broker
     ships, it is written by a `workflow_dispatch` job in the
     `infra-credentials` environment (decision 0010's second approval).
     Its value is never in git, state or a log.
   - It is honored only while the app has **zero** admins, and only for
     a sign-in whose ID token has that email with `email_verified` true,
     through the management API audience (so with multi-factor). The
     Worker then writes the admin row and a history row with reason
     `bootstrap`, in one batch.
   - From then on it is ignored, and the next deploy deletes it.
   So for a new app, Jim signs in, approves one pane card, and signs in
   again. Nothing about him is in the repo before, during or after.

5. **Blue Eel moves its admin into the app, then the sealed grant goes.**
   Its Worker, on the first request after the library change deploys,
   finds no admin row and seeds one from today's `AUTHZ_RELATIONSHIPS`
   secret (Jim's sealed grant), with reason `bootstrap`. Once that row
   is confirmed live, one PR deletes `sparkhill/authz/grants/`,
   `recipient.pub` and the `AUTHZ_PROJECT` deploy step, and retires the
   `sparkhill-authz-key` credential and the `AUTHZ_RELATIONSHIPS` secret
   in `standards/resources.toml` with Jim's approval. The ciphertext
   stays in git history; destroying the opening key (decision 0001
   item 5, crypto-shredding) makes it unreadable.

6. **Checks still fail closed.** A store error, no row, or a row naming a
   relation that isn't a level or `admin` all mean "no", now for admins
   too. That is the cost of having nothing in the repo: if the product's
   D1 is down, nobody can manage the app until it's back. Product users
   aren't affected, since admin rights are only for the management app.

7. **Recovery is the bootstrap again, or a reviewed break-glass.**
   - If every admin row is lost (a restore from before the bootstrap, a
     dropped table), the app has zero admins and item 4 runs again.
   - If admin rows exist but nobody can use them (the only admin lost
     their account), the break-glass is a one-off D1 migration in a PR,
     approved by Jim in `infra-credentials`, that removes the stranded
     admin rows with a history row and leaves zero admins, so item 4 can
     run. Its runbook lives in `auth_sdk/docs/runbooks/` and the
     reliability DR plan points to it. A second admin on every app is
     the real mitigation, which the People and access page suggests
     while an app has only one.

8. **How this fits iam decision 0001 ("every permission change goes
   through approval in pane and is tracked").** Iam 0001 governs what
   tokens and accounts may do on systems **we run** (Cloudflare, the
   forges, Auth0, Access). An app's levels, admin included, are the
   product's own authorization data, decided by the product's own
   admins, as decision 0001 already treats Blue Eel's guardians and
   educators. So:
   - **Approval:** the bootstrap is a secret write and goes through pane
     (item 4). After that, each grant is approved in the app by an
     existing admin with multi-factor sign-in (item 2), the way a
     product's owner would run it if it were its own company.
   - **Tracking:** every change, the bootstrap included, is a row in the
     app's append-only, hash-chained `<tenant>_access_history` (decision
     0002 item 5), holding `sub`s, never emails.
   - **Review:** the weekly access-history check
     ([issue](../../issues/access-history-weekly-check.md)) also reports
     each app's admin count and admin changes since last week to Jim in
     the human issues digest, as numbers only. And each app asks its
     admins to re-confirm the admin list every 90 days (iam 0001's
     `write` cadence), logged in history with reason `review`.
   Iam 0001 item 1 is amended to say that its "staff grants in products"
   means these in-app reviews and reports, not a pane gate per grant.

## Cost at scale

| Scale | Apps with management access | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 2 (Blue Eel live, Cookbook moving); about 37 projects | $0 | None near: one more D1 read per management call that already reads an appointment; D1 free is 5 million reads a day | About 3 sessions: the library and page (1), Blue Eel's move and the sealed-grant teardown (1), the review and report (1) |
| 5x | About 10 apps | $0, and less work than today: no authz key, forge secret, deploy step or yearly rotation per app | Same | No bootstrap card per new app (amendment 2026-12-19), and no per-app key work |
| 100x | About 200 apps | $0 | Jim's attention: 90-day reviews (no bootstrap cards, amendment 2026-12-19), which by then each product's own admins answer, not Jim | Same per app; the review report is generated |

## Downsides

- **No admin when D1 is down.** Today the admin comes from a Worker
  secret and passes even when D1 fails; after this, nobody can manage an
  app during a D1 outage. End users aren't affected.
- **A database edit can now make an admin.** Anyone with the product's
  D1 write token could insert an admin row. The weekly check rebuilds
  the admin list from the hash-chained history and reports any admin row
  the history doesn't explain, and the admin count change, so it is
  caught within a week, not prevented. Deploy tokens
  are per project and main-only (iam decision 0002).
- **Email as the bootstrap key.** Whoever controls Jim's verified email
  at bootstrap time could claim a new app. Mitigated by multi-factor on
  the management audience, the zero-admins condition and the secret's
  short life.
- **Admins can make admins without Jim.** That is the ask, and the
  notice to every admin and the weekly report keep it visible.

## Follow-up

Issue files, one per phase (epic "Admin in the app"):

1. auth_sdk: admin as an in-app level (done 2026-12-24,
   [`authz`](../../authz/README.md#admins-in-the-app))
2. [sparkhill: Blue Eel's admin moves into the app](../../../sparkhill/issues/admin-in-app-2-blue-eel.md)
3. [auth_sdk: retire sealed grants](../../issues/admin-in-app-3-retire-sealed-grants.md)
4. [auth_sdk: admin review and weekly admin report](../../issues/admin-in-app-4-review-and-report.md)

Cookbook's move ([phase 4 of decision 0002](../../../cookbook/issues/authz-phase-4-cookbook-grants.md))
now bootstraps Jim as in item 4 instead of sealing a grant.

## Amendments

- 2026-12-19, item 4 (Jim: "For initial bootstrap, we can just always
  have me be the first admin. Then when I log in, I can add admins.
  After that, any admin can delete any other admin as long as one admin
  remains."). **Jim is always the first admin of every app, with no
  per-app step.** His verified email is written **once**, through the
  pane approval (the `infra-credentials` job until the broker ships),
  as one bootstrap secret for every product, never in git, state or a
  log. The shared deploy task gives it to each app with management
  access as `AUTHZ_BOOTSTRAP_ADMIN`, so a new app needs no card: Jim
  signs in and is its admin. The rest of item 4 stands: it is honored
  only while the app has zero admins, only for that verified email
  through the management audience (multi-factor), and is written with a
  history row reason `bootstrap`; once an admin exists the app ignores
  it, so it is no longer deleted on the next deploy. Items 2 and 3
  already give the rest of the rule: any admin can make admins, and
  remove or demote any other admin, as long as one remains. Changing who
  bootstraps (when products become separate companies) is a new write
  of that one secret, approved in pane. Cost at scale: still $0 Now, at
  5x and at 100x; Jim's attention drops from one bootstrap card per new
  app (200 at 100x) to none, and the Claude Code effort of phase 1 is
  unchanged.

- 2026-12-24, items 1, 3 and 5, as built in phase 1. **An app moves by
  choosing it:** `Access::in_app` reads admins from the store, and
  `Access::new` keeps the sealed admin until phase 3 removes it, so
  Blue Eel is unchanged until phase 2. The triggers are a migration of
  their own, `Sql::admin_migration()`, because Blue Eel's first migration
  has already run. They also guard `INSERT`, because SQLite's `INSERT OR
  REPLACE` deletes the old row without running a delete trigger. The
  notice of a change shows to every admin for 14 days.
  **Items 2, 4 and 8 count on multi-factor sign-in, which is off**: Auth0
  Free includes no second factor (Jim, 2026-12-15,
  `infra/src/stacks/auth0_mfa.rs`). Until it is back, an admin account is
  as safe as its password or passkey, so admins should sign in with a
  passkey.

- 2026-12-26, item 4 and its 2026-12-19 amendment
  ([standards decision 0056](../../../standards/docs/decisions/0056-account-ids-not-emails.md)
  item 8). **The bootstrap secret holds Jim's account ID, not an email.**
  An address can pass to someone else, who would then own the next new
  app; an account ID can't, and it stays the same when the email
  changes. The sign-in still needs a verified email, through the management
  audience, and the app must still have no admin. A secret with an `@` in
  it matches nobody, and the Worker's log says so without the value. The
  "no access" page shows people their own account ID, to copy. This
  settles the "Email as the bootstrap key" downside above. Cost at scale:
  $0 Now, at 5x and at 100x, as before.

- 2026-12-27, items 4 and 7 and the 2026-12-26 amendment. Jim: "Maybe we
  make it so that the first person who tries to access admin becomes the
  first admin. So we don't need a separate processes. This would also be a
  break glass solution as the app italef knows how to bootstrap itself if
  all the admins got locked out somehow." Asked who may claim it, he chose
  **"Only my verified email"** over the first person to try (option 2, still
  rejected: our apps are public) and over today's workflow.
  - **The bootstrap secret holds the owner's email again**, not an account
    ID. The owner signs in to an app with no admin and is its first admin,
    as before. A secret without an `@` matches nobody, and the Worker's log
    says so without the value.
  - **Nobody types it.** Infra Mint reads the email of the Cloudflare
    account's one member, where the billing alert already gets it, and saves
    it once for every app (`apps-first-admin` in `infra/docs/secrets.toml`),
    after Jim's approval of that run. With no member or several it saves
    nothing. The Infra Bootstrap Admin workflow stays as the backup.
  - **The owner gets back in by pressing a button.** An app can't tell from
    its rows that no admin can sign in: the rows look the same. So the "no
    access" page shows **Become an admin** to the owner alone
    (`Access::recover`, `POST /api/access/owner`), also while the app has
    admins. It is a press, not automatic, so an owner whom another admin
    removed doesn't come back by only visiting. It takes nobody's access
    away, writes a history row with reason `owner-recovery`, and every admin
    sees it for 14 days. Item 7's migration stays for when the button can't
    work.
  - **Why an email, one day after choosing an account ID:** a lost account
    can't come back with the same ID, but a new account can have the same
    email. That is the lockout Jim asked about.
  - **What it costs in safety.** The secret used to matter only until an app
    had an admin; now the owner's email is a standing way in to every app.
    Whoever controls that mailbox can make an account with it and become an
    admin, and no second factor is asked for (Auth0 Free). A removed owner
    can return. What is left is the notice to every admin, the history, and
    guarding the mailbox and the account with a passkey. The "Email as the
    bootstrap key" downside is back, and larger.
  - Cost at scale: $0 Now, at 5x and at 100x; one approval for all apps, and
    none for a new app.
- 2026-12-27, item 3
  ([standards decision 0056](../../../standards/docs/decisions/0056-account-ids-not-emails.md)).
  **Making an admin still needs a level or a waiting request, but no email
  is copied from the request**: the admin's row holds a label another admin
  wrote, or nothing. The first admin's row holds neither, and the owner's
  email is still only compared, never stored.
