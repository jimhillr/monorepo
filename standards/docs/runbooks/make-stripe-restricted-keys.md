# Make the Stripe restricted keys for the portal and the money run

- **Kind:** one-time, then yearly (rotate)
- **Status:** open ([issues/human/make-stripe-restricted-keys.md](../../../issues/human/make-stripe-restricted-keys.md))
- **Time:** about 15 minutes
- **Cost:** $0. Restricted keys are free.

## What it's for

The sponsorship portal's `/go` route creates a Stripe Checkout Session
with the app and placement in its metadata
([plan](../../../cost/docs/plans/2026-12-sponsorship-portal.md#attribution-without-tracking)),
and the daily money run reads settled charges, fees and disputes to book
them in the financial ledger. Each gets its own restricted key that can do
only that. Neither key can refund, pay out or change the account: refunds
stay your own clicks.

## Why a person

Stripe has no API that creates API keys, so the first and only keys must
be made in its dashboard by the account owner. Agents never hold, make or
approve credentials (decisions
[0010](../decisions/0010-credential-second-approval.md) and
[0011](../decisions/0011-mint-secrets-by-workflow.md)).

## Before you start

- [Open the Stripe account](open-stripe-account.md) is done.
- Signed in to dashboard.stripe.com as the account owner, and to GitHub
  with admin on jimhillr/monorepo (to write `infra-credentials` secrets).

## Steps

Make each key on the API keys page (live: <https://dashboard.stripe.com/apikeys>,
test: <https://dashboard.stripe.com/test/apikeys>) > **Create restricted
key** > "Providing this key to your own website or app" (not a third party). Give
it the name shown, set **every** permission to None except the ones
listed, then create it. Copy the value straight into its GitHub secret
(<https://github.com/jimhillr/monorepo/settings/environments> >
`infra-credentials` > Add environment secret) and close the dialog. Don't save it anywhere else.

1. On the **test** API keys page, make:
   - Name `jimhillr-portal-test`, permission **Checkout Sessions: Write**.
     Secret: `STRIPE_PORTAL_TEST_KEY`.
2. On the **live** API keys page, make:
   - Name `jimhillr-portal`, permission **Checkout Sessions: Write**.
     Secret: `STRIPE_PORTAL_KEY`.
   - Name `jimhillr-ledger-read`, permissions **Charges: Read**,
     **Balance: Read** (covers balance transactions, which carry the fees),
     **Disputes: Read** and **Invoices: Read** (a monthly sponsorship's
     app is read through its invoice). Secret: `STRIPE_LEDGER_READ_KEY`.
   - Name `jimhillr-infra-read`, permissions **Products: Read** and
     **Prices: Read**. Secret: `STRIPE_INFRA_READ_KEY`, but as a
     **repository** secret
     (<https://github.com/jimhillr/monorepo/settings/secrets/actions>),
     since every PR plan reads with it.
   - Name `jimhillr-infra-apply`, permissions **Products: Write** and
     **Prices: Write**. Secret: `STRIPE_INFRA_APPLY_KEY`, in the `infra`
     environment (applies from `main` only).
3. Reply "done" in any thread. Never paste a key into a chat.

## Where secrets go

The first three are `infra-credentials` environment secrets, which only run
after your second approval (decision 0010):

| Secret | Mode | Can do | Used by |
| --- | --- | --- | --- |
| `STRIPE_PORTAL_TEST_KEY` | test | create Checkout Sessions | the portal's test deploy, so phase 2 is tried end to end with test cards and no money |
| `STRIPE_PORTAL_KEY` | live | create Checkout Sessions | the portal Worker: its deploy copies the key into the Worker secret, never into git or OpenTofu state |
| `STRIPE_LEDGER_READ_KEY` | live | read charges, balance transactions, disputes and invoices | the daily money run |
| `STRIPE_INFRA_READ_KEY` (repository secret) | live | read products and prices | the `stripe` stack's PR plans in `infra` |
| `STRIPE_INFRA_APPLY_KEY` (`infra` environment) | live | write products and prices | the `stripe` stack's applies from `main`: one product per app and its preset sponsorship amounts, so Stripe config changes only by PR (zero trust, risk decision 0003) |

Rotation is in [secret-rotation.md](../secret-rotation.md).

## Verify

The portal project (phase 2) adds a key check that runs in the
`infra-credentials` environment (after your approval): it calls Stripe
with each key and expects a Checkout Session to be created with the test
key, and a list of balance transactions (possibly empty) with the read
key, without printing either value. Then an agent deletes
`issues/human/make-stripe-restricted-keys.md`.

## Undo or rotate

<https://dashboard.stripe.com/apikeys> > the key > **Roll key**: pick "now" (or a short
overlap for the live portal key), and paste the new value over the same
GitHub secret; the next portal deploy picks it up. To retire a key, delete
it in Stripe and its secret in GitHub. Roll a key at once if it might
have leaked; Stripe's "Logs" page shows every request each key made.
