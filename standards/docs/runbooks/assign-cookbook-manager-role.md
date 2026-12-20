# Assign the cookbook-manager Auth0 role to Jim and his wife

- **Kind:** one-time (never run past step 4)
- **Status:** closed 2026-12-19 (HUM-624Z) without steps 5 and 6. Cookbook gets no separate management app or Auth0 application (Jim, 2026-12-19), so nobody can sign in with this role: curators will sign in on Cookbook itself, and access is an in-app level with Jim bootstrapped once as admin ([auth_sdk decision 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md), [one-app-with-authz](../../../cookbook/issues/one-app-with-authz.md), [authz-phase-4-cookbook-grants](../../../cookbook/issues/authz-phase-4-cookbook-grants.md)). Second-factor sign-in is tracked in [second-factor-on-auth0-free](../../../auth_sdk/issues/second-factor-on-auth0-free.md). The `cookbook-manager` role, API and Action from step 4 stay until phase 4 removes them; the settings check `auth0-cookbook-managers` confirms nobody holds the role until then. Kept to show how the Auth0 resources were made.
- **Time:** about 10 minutes
- **Cost:** $0 on the Auth0 Free plan (RBAC roles, permissions, Actions, and One-time Password / WebAuthn MFA are included in the Free plan; each curator counts as 1 of the free 25,000 monthly active users). Never turn on SMS MFA or any paid add-on.

## What it's for

Grants Jim and his wife — the cookbook's curators — the `cookbook-manager` Auth0 role (carrying the `manage:cookbook` permission for the `cookbook-manage` API, `https://jimhillr-cookbook-manage.pages.dev/api`), with multi-factor sign-in enforced by the `require-mfa-for-managers` Post-Login Action ([decision 0018](../decisions/0018-feature-flags.md), item 6; [cookbook roadmap](../../../cookbook/docs/roadmap.md)). Without this, nobody holds `manage:cookbook`, so the cookbook management app (Phases 2+) cannot be used.

## Why a person

1. **No personal data in git:** Who holds an app manager role names real people (names, emails, or Auth0 user IDs), so role assignments stay in the Auth0 dashboard and are never committed to this public repository (decision 0018, item 6).
2. **Bootstrap credential and second approval:** Adding Management API scopes to the bootstrap `infra-credentials` Auth0 app and approving the `infra-credentials` deployment on **Infra Apply** both require Jim's signed-in admin accounts ([decision 0010](../decisions/0010-credential-second-approval.md)).

## Before you start

- Signed in to `manage.auth0.com` (tenant `dev-jdadpn4pckxevrv5.us.auth0.com`) as tenant admin.
- Signed in to GitHub as `jimhillr` (with passkey / security key).
- [Set up the infra environments and bootstrap credentials](infra-credentials-environment.md) is already done.
- Both Jim and his wife have signed in to the Auth0 tenant at least once (or have accounts under **User Management > Users**).

## Steps

1. **Add the Management API scopes to `infra-credentials`.** In `manage.auth0.com` > **Applications > Applications > `infra-credentials` > APIs > Auth0 Management API** (expand the dropdown), make sure these scopes are enabled alongside the existing client and client-grant scopes, then click **Update**:
   - `read:resource_servers`, `create:resource_servers`, `update:resource_servers`
   - `read:roles`, `create:roles`, `update:roles`
   - `read:actions`, `create:actions`, `update:actions`

   (No `delete:*` scopes yet: nothing in the auth0 stack deletes today; a PR that adds a delete adds its scope, infra decision 0003.)

2. **Refresh `infra-read` through Infra Mint.** Its scopes are declared in `infra/docs/secrets.toml`; approve the Infra Mint run that the PR changing them starts (or start it by hand on `main` with no inputs), and it sets the grant in place. This adds `read:resource_servers`, `read:roles` and `read:actions` to `infra-read` so future `Infra Plan` and `Infra Drift` runs can read the new Auth0 resources.

3. **Give credential applies the state write password.** Infra Mint writes the same state write password to both `infra` and `infra-credentials` (and redeploys `tofu_state`). Without it the apply stops with "missing: TF_HTTP_PASSWORD" (that is why the Dec 4 approval of run [47233849407](https://github.com/jimhillr/monorepo/actions/runs/47233849407) failed). You can't copy the value from the `infra` environment, because GitHub secrets are write-only.

4. **Approve the `infra-credentials` apply run.** The run waiting since 2026-12-05 is [Infra Apply 47490408399](https://github.com/jimhillr/monorepo/actions/runs/47490408399); if it has expired, re-run Infra Apply on `main`. (It was queued after [#1121](https://github.com/jimhillr/monorepo/pull/1121), which adds `cookbook-manage` to the `auth0` stack, merged to `main`.) Then follow [Approve a credential change run](approve-credential-run.md) on the **Infra Apply** run so OpenTofu creates:
   - API `cookbook-manage` (`https://jimhillr-cookbook-manage.pages.dev/api`) with RS256 signing, 1-hour access tokens, RBAC enabled and permissions included in access tokens
   - Permission `manage:cookbook` on `cookbook-manage`
   - Role `cookbook-manager` with permission `manage:cookbook`
   - Post-Login Action `require-mfa-for-managers` bound to the `post-login` trigger

5. **Confirm the MFA factors are on.** They are IaC now (`infra/src/stacks/auth0_mfa.rs`): One-time Password, WebAuthn with security keys and with device biometrics, and recovery codes, with **Require Multi-factor Auth: Never** so only the `require-mfa-for-managers` Post-Login Action asks. Only look in `manage.auth0.com` > **Security > Multi-factor Auth** to confirm them; never change them there.

6. **Assign the `cookbook-manager` role to Jim and his wife.** In `manage.auth0.com` > **User Management > Roles > `cookbook-manager` > Users**:
   - Click **Assign Users**.
   - Select Jim's user account and his wife's user account, then click **Assign**.
   - Never copy user IDs, names or email addresses into git, an issue, or a chat thread.

## Where secrets go

None. Role assignments and MFA settings live only in Auth0. `Infra Mint` updates `AUTH0_INFRA_READ_*` directly in GitHub repository secrets with no value shown.

## Verify

- **User Management > Roles > `cookbook-manager` > Permissions** lists `manage:cookbook` on `cookbook-manage`.
- **User Management > Roles > `cookbook-manager` > Users** lists only Jim and his wife.
- **Actions > Triggers > post-login** shows `require-mfa-for-managers` deployed and attached.
- **Security > Multi-factor Auth** shows at least one free factor enabled (One-time Password or WebAuthn) and **Require Multi-factor Auth: Never** at the tenant level.
- Signing in as a `cookbook-manager` prompts for MFA, and requesting an access token for audience `https://jimhillr-cookbook-manage.pages.dev/api` returns `"permissions": ["manage:cookbook"]`; signing in as any other user does not.

## Undo or rotate

- **Revoke a curator:** In `manage.auth0.com` > **User Management > Roles > `cookbook-manager` > Users**, remove the user from the role. They lose `manage:cookbook` on the next token issuance (existing access tokens expire within 1 hour).
- **Reset a lost MFA device:** In `manage.auth0.com` > **User Management > Users > `<user>` > Actions > Reset Multi-factor**, so the curator re-enrolls on next sign-in.
