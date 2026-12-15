# Verify an email inside Auth0 sign-in

- **Kind:** one time (then the quarterly Infra Mint run rotates it)
- **Status:** new, 2026-12-15
- **Time:** about 3 minutes of Jim's time: one PR approval, one Infra
  Apply approval and one Infra Mint approval
- **Cost:** $0 expected: Auth0 Forms and Flows on the current plan, one
  Machine to Machine app, emails through the tenant's email provider.
  If the plan doesn't include Forms, Infra Apply fails on
  `auth0_form` and nothing else changes.

## What it's for

A management sign-in needs a verified email: the Post-Login Action in
[infra/src/stacks/auth0.rs](../../../infra/src/stacks/auth0.rs) adds the
email claim only for one, and an app refuses guardian and management
features without it.
Jim, 2026-12-15: "We should make that error much more clear and also have
it part of the auth flow so it's clear it's an auth problem not an app
problem." So when Auth0 says the email isn't verified, the Post-Login
Action shows an Auth0 Form on the sign-in page: Auth0 emails a six-digit
code, the person types it, and a Flow marks the email verified. Sign-in
then carries on, and the app gets its verified-email claim. The stack is
[infra/src/stacks/auth0_verify_email.rs](../../../infra/src/stacks/auth0_verify_email.rs).

## Why a person

Only approvals. A Flow changes a user through a **vault connection**, a
Management API app whose secret Auth0 keeps. OpenTofu makes the
connection empty, because a secret in its `setup` would land in state
(secrets rule 1). Infra Mint makes the app `jimhillr-verify-email`,
granted only `update:users` (the narrowest scope that can set
`email_verified`), and puts its id and secret straight into the
connection. No person and no GitHub secret ever holds it. Jim approves
the PR, Infra Apply and Infra Mint, because it is a credential
(decision 0010).

## Steps

1. Approve the PR that adds the form, the flows and the
   `auth0-verify-email` credential in
   [infra/docs/secrets.toml](../../../infra/docs/secrets.toml).
2. Approve **Infra Apply** first: it makes the form, the two flows and
   the empty vault connection, and updates the Post-Login Action.
3. Approve **Infra Mint**. If it ran before Infra Apply, its summary says
   the vault connection isn't made yet: run Infra Mint again by hand
   (Actions > Infra Mint > Run workflow) and approve it.

## Verify

- The Infra Mint summary lists `auth0-verify-email` as "Auth0 Flows vault
  connection `jimhillr-verify-email` (only in Auth0)".
- manage.auth0.com > Actions > Forms > Vault connections shows
  `jimhillr-verify-email` as ready.
- Sign in to a management app with an account whose email isn't
  verified: the sign-in page asks for a code, the email arrives, the code
  is accepted and the app opens. User Management > Users shows the email
  verified.

## Undo or rotate

- Rotate: raise the credential's `generation` by PR; the next Infra Mint
  rotates the secret and updates the connection in the same run. The
  scheduled quarterly run does the same.
- Undo: revert the PR. Infra Apply removes the Action change, the form
  and the flows; delete the vault connection and the
  `jimhillr-verify-email` app in the Auth0 dashboard by hand (the guard
  never lets an apply delete a vault connection).
