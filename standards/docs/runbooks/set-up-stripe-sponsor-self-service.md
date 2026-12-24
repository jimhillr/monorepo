# Let sponsors cancel and get help on their own in Stripe

- **Kind:** one-time, in test mode and then live; re-checked yearly
  through the `stripe-sponsor-self-service` row in
  [settings.toml](../../settings.toml)
- **Status:** open ([issues/human/set-up-stripe-sponsor-self-service.md](../../../issues/human/set-up-stripe-sponsor-self-service.md))
- **Time:** about 20 minutes, the test run included
- **Cost:** $0. The customer portal and receipt emails are part of
  Stripe's standard pricing; the 0.7% Billing fee on monthly
  sponsorships is already in [sponsor/docs/cost.toml](../../../sponsor/docs/cost.toml).

## What it's for

Every sponsor page and the [user guide](../../../sponsor/docs/user/README.md)
promise that Stripe emails a receipt, that a monthly sponsorship can be
changed or cancelled from the link in that email (and that cancelling
stops future payments at once), and that writing to the support email on
the receipt gets a refund. Those promises are true only when the Stripe
settings below are on. Without them a monthly sponsor may have no way to
stop paying, which is risk R3 in
[sponsor/docs/threat.md](../../../sponsor/docs/threat.md) and blocks the
live key.

## Why a person

Stripe's email settings and public business details have no API an agent
may use, and agents never write to Stripe by hand (risk decision 0003).
The customer portal's settings could later move into the `infra` stripe
stack ([infra/issues/stripe-stack.md](../../../infra/issues/stripe-stack.md)).

## Before you start

- Signed in to <https://dashboard.stripe.com> as the account owner.
- Do it in **test mode** first (the toggle at the top right), then again
  in live mode: Stripe keeps most of these settings apart per mode.
- Stripe moves its menus now and then. If a link doesn't open the right
  page, press `/` in the dashboard and type the setting's name.

## Steps

1. **Receipts for every payment.** Settings > Customer emails,
   <https://dashboard.stripe.com/settings/emails>: turn on **Successful
   payments** and **Refunds**. Save.
2. **Emails for monthly renewals.** Settings > Billing > Subscriptions and
   emails, <https://dashboard.stripe.com/settings/billing/automatic>: turn
   on sending **finalized invoices and receipts** for subscriptions, and
   under the manage-subscription link choose **Link to a Stripe-hosted
   page**. Save.
3. **Customer portal.** Settings > Billing > Customer portal,
   <https://dashboard.stripe.com/settings/billing/portal>: activate it;
   under Subscriptions turn on **Cancel subscriptions** and pick
   **Cancel immediately** (the guide says cancelling stops future payments
   at once); leave pausing, switching plans and coupons off; under
   Business information set the headline to "Manage your jimhillr
   sponsorship". Save.
4. **Support email.** Settings > Business > Public details,
   <https://dashboard.stripe.com/settings/public>: set **Support email**
   to an inbox you read (it appears on every receipt), and leave the
   support phone empty. Save.
5. **Test it** (test mode): open an app's sponsor page, sponsor $5
   **monthly** with the card 4242 4242 4242 4242 and an email you can
   read. Check Stripe brings you back to `sponsor.jimhillr.com` and the
   receipt arrives with a manage link, open it, cancel, and see the
   subscription show as cancelled in the dashboard. Then
   sponsor $5 **one time**, refund it from the dashboard, and check the
   refund email arrives.
6. Repeat steps 1 to 4 in live mode, then reply "Stripe self-service on"
   in the thread with HUM-557F.

## Where secrets go

None: this task makes no secret.

## Verify

The test in step 5 passes. An agent then marks risk R3 closed in
[sponsor/docs/threat.md](../../../sponsor/docs/threat.md) and PH-306 met
in [live-readiness.md](../../../sponsor/docs/live-readiness.md), and
deletes the human task.

## Undo or rotate

Each setting is a toggle on the same page; turn it back. Turning the
customer portal or the receipts off breaks the promise on every sponsor
page, so change the pages in the same breath.
