# Change who becomes every app's first admin

- **Kind:** on demand: only when Infra Mint can't tell who the owner is, or
  the owner should sign in with another email
- **Status:** a backup. Infra Mint saves the first one by itself
- **Time:** about 2 minutes
- **Cost:** $0: one Actions job of under a minute

## What it's for

An app's admins are people in the app, not in the repo
([auth_sdk decision 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)).
The first one is the apps' owner: whoever signs in with the email in the
secret `AUTHZ_BOOTSTRAP_ADMIN`, verified. The shared deploy gives that
secret to each app with management access. It does two things:

- In an app with **no admin**, the owner is made its first admin by signing
  in.
- In an app whose admins **can't sign in**, the owner signs in, sees "You
  don't have access to these pages" and presses **Become an admin**.

Everyone else is refused, whoever gets there first.

**You normally don't need this.** Infra Mint reads the email of the
Cloudflare account's one member and saves it (`apps-first-admin` in
[`infra/docs/secrets.toml`](../../../infra/docs/secrets.toml)), after Jim
approves its run. Use these steps when:

- the Infra Mint summary says "skipped: the Cloudflare account doesn't have
  exactly one member"; or
- you sign in to the apps with another email than your Cloudflare account's;
  or
- someone else should be the owner.

An email saved here stays: Infra Mint only fills it in when it is missing.

## Why a person

It decides who can run every app, so only Jim may start the workflow and
approve it. The email names a person, so it is never written in the repo.

## Before you start

- Signed in to GitHub as `jimhillr`, with your passkey. The workflow does
  nothing for anyone else.
- The email must be verified on your jimhillr account: an unverified one
  never matches.
- Protect that mailbox and that account. Whoever controls the email can make
  an account with it and become an admin of every app, at any time. Use a
  passkey on the account and a second factor on the mailbox: our sign-in asks
  for no second factor (Auth0 Free includes none).

## Steps

1. Open **Actions > Infra Bootstrap Admin**
   (`https://github.com/jimhillr/monorepo/actions/workflows/infra-bootstrap-admin.yml`)
   and press **Run workflow** on `main`.
2. Type the email in both boxes and press **Run workflow**.
3. Open the run, press **Review deployments**, tick `infra-credentials` and
   press **Approve and deploy**. If you didn't start the run yourself,
   reject it.
4. Each app has it after its next deploy.

## Where secrets go

`AUTHZ_BOOTSTRAP_ADMIN`, a secret of GitHub's `production` environment,
then a Worker secret of the same name in each app whose `mise.toml` sets
`AUTHZ_IN_APP_ADMINS`, or names it in `WORKER_SECRETS` (a Worker without
static assets, such as Bear Down's). An app that deploys from its own
`deploy-<project>` environment (iam decision 0002) needs it there too:
the PR that moves the app has to add that.

**Who can see it:** nobody can read either secret back, Jim included:
GitHub and Cloudflare only let you replace them. Jobs that deploy an app
with management access from `main` can use it, and so can that app's
Worker. Once someone is an admin, their account ID and email are also in
that app's own database, and its admins see the email on **People and
access**.

The email is never in git or an artifact. The workflow masks it before
anything else and never puts it where GitHub prints a step's settings. The
repository is public, and we could not confirm in GitHub's documentation
that the boxes you fill in are never shown to others, which is one more
reason to let Infra Mint do it.

## Verify

- The run is green, and its summary says "Saved the owner's email".
- Its log shows `***`, never the email.
- The next deploy of an app with in-app admins says `set the Worker secret
  AUTHZ_BOOTSTRAP_ADMIN`.
- After you sign in to an app with no admin, **People and access** lists you
  as **Admin**, and its history says you became the first admin.

## Undo or rotate

- **Someone else as the owner:** run it again with their email. People who
  are admins already stay admins; remove them on **People and access**.
- **Wrong email typed:** run it again, then deploy the apps. If the wrong
  person already became an admin, remove them on **People and access**; if
  they are the only admin, press **Become an admin** first.
- **Stop it:** delete the secret in **Settings > Environments >
  production**, and in each Worker. Infra Mint saves the Cloudflare
  account's email again on its next run, so also remove `apps-first-admin`
  from `infra/docs/secrets.toml`. A new app then has no way to get its first
  admin.
