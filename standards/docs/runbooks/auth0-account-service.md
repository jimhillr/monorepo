# Let the account service block, delete and look up Auth0 users

- **Kind:** one time (then the quarterly Infra Mint run rotates it)
- **Status:** made 2026-12-23; `read:users` added 2026-12-30, which needs
  one more Infra Mint approval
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

It also looks up an account's current email, or the account behind an email
somebody typed, for the product that asks, so no product has to keep one
([standards decision 0056](../decisions/0056-account-ids-not-emails.md)
items 5 to 7).

The app holds three Management API permissions:

| Permission | For |
| --- | --- |
| `update:users` | Blocking the user. Auth0 has nothing narrower; it could also change an email or password, which this service never does |
| `delete:users` | Deleting the user once every product has erased their data |
| `read:users` | Two uses. Looking up one confirmed email or the account behind it (decision 0056); and finding accounts whose email was never confirmed, to remind and then remove them ([auth_sdk decision 0009](../../../auth_sdk/docs/decisions/0009-first-sign-in-says-what-happened.md), not built yet). Auth0 has nothing narrower; it could read every user, which this service never does |

## Why a person

Only approvals: it is a credential (decision 0010). Jim approves the PR
that declares it in [infra/docs/secrets.toml](../../../infra/docs/secrets.toml)
(`auth0-account`), and the Infra Mint run that waits in
`infra-credentials`.

## Before you start

- The PR that adds `auth0-account` has landed.

## Steps

1. When **Infra Mint** waits for approval after the PR lands, check that
   its plan adds only `auth0-account` with the permissions above, and
   approve it. When only a permission was added, as `read:users` was, the
   summary says the app's grant was set to the declared scopes: the secret
   stays the same and nothing is deployed again.
2. Nothing else: when it made or rotated the key, Infra Mint queues the
   deploy that hands it to the Worker.

## Where secrets go

`AUTH0_ACCOUNT_CLIENT_SECRET`, with `AUTH0_ACCOUNT_CLIENT_ID` and
`AUTH0_ACCOUNT_DOMAIN`, which aren't secret, in GitHub's `production`
environment. The deploy of `auth_sdk/account_worker`, and no other, puts
the id and secret into its Worker secrets.

## Verify

- The Infra Mint summary lists `auth0-account`.
- The next deploy of `auth_sdk/account_worker` says `set the Worker secret
  AUTH0_ACCOUNT_CLIENT_SECRET`.
- For `read:users`: the Worker's log says `Auth0 lookup: 403` for a lookup
  before the approval, and `account lookup: <product> <reason>: <n> today`
  after it.

## Undo or rotate

- Rotate: raise the credential's `generation` by PR; Infra Mint rotates
  the secret and queues the deploy. The quarterly run does the same.
  Auth0's old secret stops at once, so until the deploy the hourly run
  fails and then tries again.
- Undo: delete the declaration by PR, then delete the app
  `jhr-sv-p1-aa57ecnj` in the Auth0 dashboard.
