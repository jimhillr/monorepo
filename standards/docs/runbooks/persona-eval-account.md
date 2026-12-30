# Decide whether production evals run as a persona

- **Kind:** one-time
- **Status:** done 2026-12-29 (HUM-62JY): option A, no account
  ([evals decision 0002](../../../evals/docs/decisions/0002-two-piles-of-evals.md),
  item 6). Kept in case that is looked at again
- **Time:** about 10 minutes to decide; about 20 more if you choose an account
- **Cost:** $0. An eval account is one more user in the shared Auth0 tenant's free plan (25,000 monthly active users), far under its limit.

## What it's for

[auth_sdk decision 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
item 8 runs every app as each of its personas in tests, under
`wrangler dev` with local D1 and synthetic accounts signed by the test
token signer (`auth_sdk_token_check` feature `test-identities`). That
already works with no account and no secret.

Running a persona against a **live** app (a production eval) is different:
it needs a real account that holds the `tester` level in each app, and
its credentials stored where the eval runner can use them. That account
could see every app as any persona at any time, so it is your choice.
Nothing is blocked while you decide; only production persona evals wait.

## Why a person

It creates a standing sign-in to live apps and a credential to keep.
Agents never approve a credential (AGENTS.md, secrets/AGENTS.md), and
standing access to a live system goes against just-in-time access (risk
decision 0003) unless you accept it as an exception.

## Before you start

- Read decision 0007 items 5, 6 and 8: a persona only narrows and works
  only on `sample` rows, so an eval account as a persona never reaches a
  real person's data.

## Steps

1. Choose one, and tell an agent in any thread, quoting HUM-62JY:
   - **A. No persona evals in production.** Personas are tested only under
     `wrangler dev`. Nothing is created. (Recommended for now: $0, no
     credential, and the tests already cover each persona.)
   - **B. One eval account.** An Auth0 user `evals@` on a domain you own,
     signing in with a password the eval runner keeps as a secret, given
     the `tester` level in the apps you name.
2. If you chose B, the agent writes the account and its grants as IaC in
   `infra` and the secret's entry in `infra/docs/secrets.toml`; approve
   that PR and the credential change in pane as usual.

## Where secrets go

None for A. For B, the eval account's password is minted into the
`infra-credentials` environment by the agent's PR, never in git, OpenTofu
state, a chat or a note.

## Verify

For A: the agent records the choice as an auth_sdk decision and deletes
the issue file. For B: an eval run that signs in as a persona shows the
persona banner in its screenshot, and the app's flag history shows the
eval account turning the persona on.

## Undo or rotate

Remove the eval account's `tester` level on each app's People and access
page (it stops working on its next request), then delete the account in
`infra`. To rotate, re-mint its password through secret management.
