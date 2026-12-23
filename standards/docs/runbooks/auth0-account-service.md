# Let the account service block and delete Auth0 users

- **Kind:** one time (then the quarterly Infra Mint run rotates it)
- **Status:** new, 2026-12-23
- **Time:** about 2 minutes of Jim's time: one PR approval and one Infra
  Mint approval
- **Cost:** $0: one Machine to Machine app on Auth0 Free, two GitHub
  secrets

## What it's for

**Delete my account** ends with the person's Auth0 user being blocked and
then deleted
([auth_sdk decision 0008](../../../auth_sdk/docs/decisions/0008-delete-my-account.md)).
The account service, a private Worker, does it with its own Auth0 app
`jhr-sv-p1-aa57ecnj`. Without the key every delete is refused with "try
again later", and nothing changes.

The app holds two Management API permissions:

| Permission | For |
| --- | --- |
| `update:users` | Blocking the user. Auth0 has nothing narrower; it could also change an email or password, which this service never does |
| `delete:users` | Deleting the user once every product has erased their data |

## Why a person

Only approvals: it is a credential (decision 0010). Jim approves the PR
that declares it in [infra/docs/secrets.toml](../../../infra/docs/secrets.toml)
(`auth0-account`), and the Infra Mint run that waits in
`infra-credentials`.

## Before you start

- The PR that adds `auth0-account` has landed.

## Steps

1. When **Infra Mint** waits for approval after the PR lands, check that
   its plan adds only `auth0-account` with the two permissions above, and
   approve it.
2. Nothing else: Infra Mint queues the deploy that hands the key to the
   Worker.

## Where secrets go

`AUTH0_ACCOUNT_CLIENT_SECRET`, with `AUTH0_ACCOUNT_CLIENT_ID` and
`AUTH0_ACCOUNT_DOMAIN`, which aren't secret, in GitHub's `production`
environment. The deploy of `auth_sdk/account_worker`, and no other, puts
the id and secret into its Worker secrets.

## Verify

- The Infra Mint summary lists `auth0-account`.
- The next deploy of `auth_sdk/account_worker` says `set the Worker secret
  AUTH0_ACCOUNT_CLIENT_SECRET`.

## Undo or rotate

- Rotate: raise the credential's `generation` by PR; Infra Mint rotates
  the secret and queues the deploy. The quarterly run does the same.
  Auth0's old secret stops at once, so until the deploy the hourly run
  fails and then tries again.
- Undo: delete the declaration by PR, then delete the app
  `jhr-sv-p1-aa57ecnj` in the Auth0 dashboard.
