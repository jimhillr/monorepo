# Set up Auth0

- **Kind:** one-time (done; keep for a rebuild)
- **Status:** done before 2026-11-26. Its URLs move to the `auth0` stack in
  `infra` once [Create the Auth0 IaC
  applications](auth0-iac-credentials.md) is done.
- **Time:** about 15 minutes from scratch
- **Cost:** $0 on the Free plan (25,000 monthly active users, 1,000 M2M
  tokens a month). The custom domain `account.jimhillr.com` needs a card
  on file for verification (Jim added one, 2026-12-12, HUM-E6PV).

## What it's for

The shared jimhillr account: sign-in for every jimhillr app through
`auth_sdk` (decision 0027, [the user pool](../../../infra/docs/auth0-user-pool.md)).
Auth0 is an approved exception vendor. The tenant slug
`dev-jdadpn4pckxevrv5` is permanent in Auth0, so people see
`account.jimhillr.com` instead, and the tenant's friendly name is
`jimhillr` (set by the `auth0` stack in `infra`).

## Why a person

Creating the tenant needs a signed-in person, and until the IaC apps
exist nothing can create applications.

## Before you start

- An email address for the account.

## Steps

1. Sign up at auth0.com on the Free plan. The tenant is
   `dev-jdadpn4pckxevrv5.us.auth0.com`; it's in `AUTH0_DOMAIN` in
   `cahokia/web/src/main.rs` and `cookbook/web/src/main.rs`.
2. Applications > Create Application > Single Page Application, named
   `Cahokia`. Allowed Callback URLs: `https://cahokia.jimhillr.com/` and
   `https://jimhillr-cahokia.pages.dev/`, never a wildcard or localhost,
   which would let a preview or a program on someone's computer collect
   their sign-in. Allowed Web Origins and Allowed Logout URLs: the same without the
   trailing slash. Its client ID goes in `CLIENT_ID` in
   `cahokia/web/src/main.rs` (it's public).
3. The same for `Cookbook`, with `cookbook` in place of `cahokia` in both
   addresses, and `CLIENT_ID` in `cookbook/web/src/main.rs`.
4. Settings > Subscription: Free, no card.

The URL lists here mirror `infra/out/auth0/main.tf.json`; once the stack
applies, that file is the source and the dashboard edits stop. An application
that file makes prints its client ID in every plan, so nobody copies it from
the dashboard ([infra/README.md](../../../infra/README.md)).

## Where secrets go

None: SPA client IDs are public. The Management API apps are in [Create
the Auth0 IaC applications](auth0-iac-credentials.md) and [Set up the
infra-credentials environment](infra-credentials-environment.md).

## Verify

Sign in works on `cahokia.jimhillr.com` and `cookbook.jimhillr.com`. The settings checks `auth0-cahokia-app` and
`auth0-billing` answer "ok".

## Undo or rotate

Nothing to rotate for an SPA. Deleting an application breaks that site's
sign-in.
