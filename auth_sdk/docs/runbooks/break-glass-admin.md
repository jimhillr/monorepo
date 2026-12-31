# Replace an app's admins when none can sign in

Part of the [break-glass disaster recovery plan](../../../reliability/docs/plans/2026-12-break-glass-dr.md),
procedure 6, and [decision 0006](../decisions/0006-admin-is-an-in-app-role.md) item 7.

- **Kind:** on demand (every admin of an app has lost their account)
- **Status:** ready, not yet rehearsed on a live app
- **Time:** a minute with the owner's button; about 30 minutes without it
- **Cost:** $0

## What it's for

An app always has at least one admin, and its database refuses to drop the
last one. So when no admin can sign in any more, nobody can make a new
one, except the apps' owner: whoever signs in with the owner's verified
email.

**Try this first.** The owner signs in to the app, opens its admin pages, sees
"You don't have access to these pages" and presses **Become an admin**. It
takes nobody's access away, and every admin sees it for 14 days. Then remove
the lost admin on **People and access**, and make a second admin. A lost
jimhillr account isn't in the way: a new account with the same email works.
To use another email, first
[change who becomes every app's first admin](../../../standards/docs/runbooks/bootstrap-first-admin.md).

The rest of this page is for when that doesn't work. It removes every admin
in one reviewed migration, and the app's first admin is then made again as if
the app were new.

Users notice nothing, and everyone else keeps their level. While the app
has no admin, nobody can manage it.

**First check it's needed:**

- Can another admin sign in? They can remove the lost one and make a new
  one on **People and access**. Stop here.
- Can the account be recovered (a password reset, a recovery code)? Do
  that instead.
- Is the app's database down or its admin rows gone? Restore it
  ([disaster recovery](../../../reliability/docs/runbooks/disaster-recovery.md),
  case B). An app with no admin rows makes its first admin again by
  itself.

## Why a person

It takes away every admin's access, so only Jim decides it (rule 1 of the
plan). An agent may write the migration and open the PR.

## Before you start

- Jim has said yes, in an incident record.
- `AUTHZ_BOOTSTRAP_ADMIN` holds the email of whoever should be the first
  admin, and they can sign in with it, verified
  ([Change who becomes every app's first admin](../../../standards/docs/runbooks/bootstrap-first-admin.md)).
- The app's admins are in the app: its `mise.toml` sets
  `AUTHZ_IN_APP_ADMINS`, or names `AUTHZ_BOOTSTRAP_ADMIN` in
  `WORKER_SECRETS`.

## Steps

`<tenant>` is the app's table prefix, such as `blue_eel`.

1. **Read the newest history row's number and hash.** Jim runs this, in
   the Cloudflare dashboard (**Storage & Databases > D1 > the app's
   database > Console**). It names nobody:

   ```sql
   SELECT id, hash FROM <tenant>_access_history ORDER BY id DESC LIMIT 1;
   ```

   If it answers no row and the app has a `<tenant>_history_starts` table,
   every row is over three years old and gone: use
   `SELECT id, hash FROM <tenant>_history_starts WHERE log = 'access';`.

2. **Make the migration** and give it the app's next migration number:

   ```bash
   cd auth_sdk/authz
   cargo run --quiet --features levels --example break_glass_admin -- \
     <tenant> <id> <hash> > ../../<app>/migrations/<number>_break_glass_admin.sql
   ```

   It adds a history row that says every admin was removed, removes the
   admin rows, and puts the guard back. It holds no account ID or email.
3. **Open a PR** with only that file. Jim approves it, and it lands and
   deploys like any other change.
4. **The new first admin signs in** to the app and opens **People and
   access**.
5. **Make a second admin** on the same page.

If anyone's access changed between steps 1 and 3, the migration fails and
the deploy stops with nothing changed. Start again from step 1 with a new
file in place of the old one.

## Where secrets go

None new. `AUTHZ_BOOTSTRAP_ADMIN` is described in its own runbook.

## Verify

- **People and access** lists only the new admins, and its history says
  "Every admin was removed with the emergency steps" and then who became
  the first admin.
- The lost account, if it can still sign in, sees "You don't have access
  to these pages".

## Undo or rotate

A removed admin comes back like anyone else: they ask for access and an
admin makes them one. The migration stays in the repo and runs only once
on each database. A new or restored database would run it with a history
that doesn't match, so delete the file in a later PR, once it has run
everywhere the app is deployed.
