# Tag the Auth0 tenant Production

- **Kind:** one-time (keep for a rebuild or a new product tenant)
- **Status:** done 2026-12-12 (Jim tagged the tenant Production; he deleted the Google and Apple connections at the same time)
- **Time:** about 5 minutes
- **Cost:** $0. The tag changes rate limits, not the plan: the tenant stays
  on the Free plan (25,000 monthly active users).

## What it's for

Auth0 marks every new tenant **Development**. The shared jimhillr account
tenant ([user pool](../../../infra/docs/auth0-user-pool.md)) serves live
sign-in for every jimhillr app, so it should be tagged **Production**:
Auth0 applies its production rate limits only to tenants with that tag,
and says to set it before going live
([Auth0: set up multiple environments](https://auth0.com/docs/get-started/auth0-overview/create-tenants/set-up-multiple-environments)).
The dashboard also flags social connections still on Auth0's developer
keys, which Auth0 says must not be used in production
([Auth0: developer keys](https://auth0.com/docs/authenticate/identity-providers/social-identity-providers/devkeys)).
The rest of going live (MFA factors, custom domain, email provider) is IaC
or tracked in `infra/issues/auth0-production-readiness.md`.

## Why a person

The Management API has no endpoint for the environment tag (it isn't in
`/api/v2/tenant/settings`), so the `infra` auth0 stack can't set it. Only
the dashboard, or Auth0 support, can.

## Before you start

- Signed in to manage.auth0.com as the tenant's admin, on tenant
  `dev-jdadpn4pckxevrv5` (friendly name `jimhillr`).

## Steps

1. Open [manage.auth0.com](https://manage.auth0.com/) > **Settings** >
   **General**.
2. Under **Environment Tag**, choose **Production** and click **Save**.
3. Open **Authentication > Social**. For each connection listed, note its
   name and whether it shows a warning about Auth0 development keys
   ("Dev Keys"). Don't change anything there: a connection's keys are a
   credential, and turning one off changes who can sign in.
4. Reply to the thread with the list from step 3 (for example
   "google-oauth2 on dev keys" or "no social connections").

## Where secrets go

None. This task makes no secret. If a social connection needs its own
OAuth client later, its secret is minted and declared under
[secrets/AGENTS.md](../../../secrets/AGENTS.md), never typed into a chat.

## Verify

**Settings > General** shows Environment Tag **Production**, and the
tenant switcher shows the Production badge.

## Undo or rotate

Set the tag back to **Development** on the same page. Nothing else
changes.
