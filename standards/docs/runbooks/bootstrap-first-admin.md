# Save the account ID of every app's first admin

- **Kind:** one-time, and again only when someone else should be the
  first admin of new apps
- **Status:** open (issues/human/bootstrap-first-admin.md)
- **Time:** about 3 minutes
- **Cost:** $0: one Actions job of under a minute

## What it's for

An app's admins are people in the app, not in the repo
([auth_sdk decision 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)).
The first one has to come from somewhere: this saves one account ID as
the secret `AUTHZ_BOOTSTRAP_ADMIN`, and the shared deploy gives it to each
app with management access. When that account signs in to an app that has
no admin, it becomes the admin. From then on the app ignores the secret.

An account ID, not an email: it stays the same when you change your email,
and nobody else can ever get it
([decision 0056](../decisions/0056-account-ids-not-emails.md) item 8).

Without it a new app has no admin and nobody can manage it. Nothing else
breaks. Blue Eel doesn't need it: its admin moves over from the repo.

## Why a person

It decides who runs every new app, so only Jim may start the workflow and
approve it. The account ID names a person, so it is never written in the
repo.

## Before you start

- Signed in to GitHub as `jimhillr`, with your passkey. The workflow does
  nothing for anyone else.
- Copy the account ID of the account you sign in to our apps with. It has
  a `|` in it and no `@`, such as `auth0|abc123`. Either:
  - in the [Auth0 dashboard](https://manage.auth0.com), open **User
    Management > Users**, open your account and copy its **user_id**; or
  - once an app shows "You don't have access to these pages" to people who
    aren't its admin (none does yet on 2026-12-26), sign in there: your
    account ID is at the bottom.
- That account's email must be verified: an unverified one never matches.
- Use a passkey on that account, not only a password: no second factor is
  asked for (Auth0 Free includes none).

## Steps

1. Open **Actions > Infra Bootstrap Admin**
   (`https://github.com/jimhillr/monorepo/actions/workflows/infra-bootstrap-admin.yml`)
   and press **Run workflow** on `main`.
2. Paste the account ID in both boxes and press **Run workflow**.
3. Open the run, press **Review deployments**, tick `infra-credentials` and
   press **Approve and deploy**. If you didn't start the run yourself,
   reject it.
4. Sign in to each new app after its next deploy. You are its admin; make
   someone else you trust an admin too, on **People and access**.

## Where secrets go

`AUTHZ_BOOTSTRAP_ADMIN`, a secret of GitHub's `production` environment,
then a Worker secret of the same name in each app whose `mise.toml` sets
`AUTHZ_IN_APP_ADMINS`. An app that deploys from its own
`deploy-<project>` environment (iam decision 0002) needs it there too:
the PR that moves the app has to add that.

**Who can see it:** nobody can read either secret back, Jim included:
GitHub and Cloudflare only let you replace them. Jobs that deploy an app
with management access from `main` can use it, and so can that app's
Worker. Once someone is the first admin, their account ID and email are
also in that app's own database, and its admins see the email on **People
and access**.

The account ID is never in git, OpenTofu state or an artifact. The workflow
masks it before anything else and never puts it where GitHub prints a
step's settings. The repository is public, and we could not confirm in
GitHub's documentation that the boxes you fill in are never shown to
others. If they were, an account ID opens nothing by itself and holds no
name or address.

## Verify

- The run is green, and its summary says "Saved the first admin's account
  ID".
- Its log shows `***`, never the account ID.
- The next deploy of an app with in-app admins says `set the Worker secret
  AUTHZ_BOOTSTRAP_ADMIN`.
- After you sign in, **People and access** lists you as **Admin**, and
  its history says you became the first admin.

## Undo or rotate

- **Someone else for new apps:** run it again with their account ID.
  Apps that have an admin don't change.
- **Wrong account ID typed:** run it again before the next app without an
  admin is deployed. If the wrong person already became an admin, follow
  [Replace an app's admins when none can sign in](../../../auth_sdk/docs/runbooks/break-glass-admin.md).
- **Stop it:** delete the secret in **Settings > Environments >
  production**, and in each Worker. A new app then has no way to get its
  first admin.
