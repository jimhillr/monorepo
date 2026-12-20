# Make the Stripe restricted keys

- **Kind:** on demand (one key at a time, when the job that holds it
  exists), then yearly (roll)
- **Status:** open ([issues/human/make-stripe-restricted-keys.md](../../../issues/human/make-stripe-restricted-keys.md)):
  the portal key now; the others later
- **Time:** about 5 minutes a key
- **Cost:** $0. Restricted keys are free.

## What it's for

Each job that talks to Stripe gets its own restricted key that can do only
that job, held only by that job:

| Key | Can do | Held by | When |
| --- | --- | --- | --- |
| `STRIPE_PORTAL_KEY` | Checkout Sessions: Write | The portal Worker `jimhillr-sponsor`, as a Worker secret | **Now**, once the portal is deployed: a test key first, then the live one once Jim signs off the testing and the page |
| `STRIPE_LEDGER_READ_KEY` | Charges, Balance, Disputes and Invoices: Read | The daily money run, wherever it runs | Later, when the money run books Stripe payments (cost/issues/sponsor-portal-phase-2-attributed-revenue.md) |
| `STRIPE_INFRA_READ_KEY`, `STRIPE_INFRA_APPLY_KEY` | Products and Prices: Read, and Write | The `infra` `stripe` stack | Later, when that stack exists (infra/issues/stripe-stack.md) |

None can refund, pay out or change the account: refunds stay your own
clicks. A key lives only with the one job that uses it: never in git,
OpenTofu state, a GitHub secret, a chat or a note (stance rule 10, "fewer
copies"; the same posture as the GitHub App keys in
[github-apps.md](../../../forge/docs/runbooks/github-apps.md)). When the
secret management's Secrets Store is live, keys move there instead.

## Why a person

Stripe has no API that creates API keys, so each key must be made in its
dashboard by the account owner and put once where its job reads it. Agents
never hold, make or approve credentials (decisions
[0010](../decisions/0010-credential-second-approval.md) and
[0011](../decisions/0011-mint-secrets-by-workflow.md)), and never write to
a live system by hand (risk decision 0003).

## Before you start

- Keys are never kept anywhere but their target secret ("A key lives only
  in its target secret" in [secrets/AGENTS.md](../../../secrets/AGENTS.md)).
  If one is lost or might have leaked, roll it (below); never look for a
  copy.
- [Open the Stripe account](open-stripe-account.md) is done.
- An agent has told you the portal Worker `jimhillr-sponsor` is deployed.
- Signed in to dashboard.stripe.com as the account owner, and to
  dash.cloudflare.com.

## Steps

Stripe moves its menus now and then, so each step links straight to its
page. If a link doesn't open the right page, press `/` in the Stripe
dashboard and type the setting's name.

### The portal key (now)

Do steps 1 and 2 in one sitting, only after an agent says the Worker is
deployed: the key goes straight from Stripe into its Worker secret and
nowhere else, not even a password manager (Jim, 2026-12-07: "If we lose
it, we rotate it").

1. In one tab open the Worker's secrets: <https://dash.cloudflare.com> >
   Workers & Pages > `jimhillr-sponsor` > Settings > Variables and Secrets
   > **Add**, name `STRIPE_PORTAL_KEY`. **Set the type to Secret, never
   Text.** A Text value stays readable in that Worker version's settings
   for as long as the version exists, and the next deploy replaces it, so
   a key added as Text has leaked and must be rolled (it happened on
   2026-12-08). Every deploy now fails if a binding named like a secret
   isn't a Secret (`deploy:secret-types` in the shared Worker tasks).
2. In another tab open the **test** API keys page,
   <https://dashboard.stripe.com/test/apikeys>. Press **Create restricted
   key**, choose "Providing this key to your own website or app", name it
   `jimhillr-portal-test`, set every permission to None except
   **Checkout Sessions: Write**, and create it. The value starts `rk_test_`
   (live: `rk_live_`); the portal refuses any other kind of key, a
   standard `sk_` key included, and stays at "opens soon". Copy the value into the
   Cloudflare field, press **Deploy**, and close the Stripe dialog.
3. Reply "test key on" in the thread. An agent checks the secret is on
   the Worker (its name only, through the Cloudflare API) and gives you
   the test plan: sponsor from an app's page with Stripe's test card
   (4242 4242 4242 4242, any future date, any CVC), then check the
   payment and its `app` and `placement` metadata in Stripe's test
   dashboard. The Stripe seat is already on in `sponsor/seats.toml`.
4. Only once Jim is happy with the testing and the sponsor page (Jim,
   2026-12-08: "I am not going to make production keys until we are happy
   with the testing and the sponsor page"): on the **live** page,
   <https://dashboard.stripe.com/apikeys>, make the same key named
   `jimhillr-portal` (check the key's permission list shows Checkout
   Sessions: Write and nothing else, and leave its IP restriction off:
   Workers send from Cloudflare's changing addresses), and in Cloudflare **edit** `STRIPE_PORTAL_KEY` to
   the live value. Then delete `jimhillr-portal-test` in Stripe. Reply
   "live key on".

### The money run's key (later)

When an agent asks: on <https://dashboard.stripe.com/apikeys> make
`jimhillr-ledger-read` with **Charges: Read**, **Balance: Read**,
**Disputes: Read** and **Invoices: Read**. The agent's message says where
the money run reads it.

### The infra keys (later)

When an agent asks: make `jimhillr-infra-read` (**Products: Read**,
**Prices: Read**) and `jimhillr-infra-apply` (**Products: Write**,
**Prices: Write**). The `stripe` stack's runbook says where they go.

## Where secrets go

`STRIPE_PORTAL_KEY`: only the Worker secret on `jimhillr-sponsor`. The
others: as the agent's request says, never more than one place each.
Rotation is in [secret-rotation.md](../secret-rotation.md).

## Verify

The portal page for an app shows the sponsor form instead of "opens soon"
once the seat is `on`, and a test checkout appears in Stripe's test
dashboard with `app` and `placement` in its metadata. Then an agent
deletes `issues/human/make-stripe-restricted-keys.md` when the last key
in use is made.

## Undo or rotate

<https://dashboard.stripe.com/apikeys> > the key > **Roll key** (pick a
short overlap for the live portal key), then edit the Worker secret in
Cloudflare to the new value. To retire a key, delete it in Stripe and its
secret where it is held. Roll a key at once if it might have leaked;
Stripe's request logs show every request each key made.
