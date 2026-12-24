# Put a card on file in Auth0 for the sign-in domain

- **Kind:** one-time
- **Status:** done 2026-12-12 (HUM-E6PV): Jim added the card, and `account.jimhillr.com` has been the live sign-in address since 2026-12-15. The page template still needs a paid plan ([issue](../../../infra/issues/sign-in-page-template-paid-plan.md)). Kept for a rebuild
- **Time:** about 5 minutes
- **Cost:** $0. Auth0's free plan includes one custom domain; the card is
  only verified, never charged. The Auth0 budget
  ([cost/budgets/auth0.toml](../../../cost/budgets/auth0.toml)) is `billed`
  at $0 a month, so any charge is over budget.

## What it's for

Jim, 2026-12-12, asked for the sign-in page to look like the public
jimhillr site and to have its own address, and picked
`account.jimhillr.com`. Auth0 serves a custom page template (the sunrise
header around the sign-in box) only on a custom domain, and a free tenant
can add a custom domain only with a verified card on file. Without the
card, the `infra` apply that creates `auth0_custom_domain.sign_in` fails,
and the page keeps Auth0's layout with only the jimhillr colors.

## Why a person

A payment card is Jim's alone to add ([cost decision 0002](../../../cost/docs/decisions/0002-vendor-budgets.md)):
Auth0 has no API or OpenTofu resource for it, and agents never put a card
on any vendor.

## Before you start

- Signed in to <https://manage.auth0.com> as a tenant admin of
  `dev-jdadpn4pckxevrv5` (US).
- A card you are happy to have verified (Auth0 may place a small
  temporary authorization that is released).

## Steps

1. Open **manage.auth0.com > Branding > Custom Domains**.
2. When it says a verified credit card is needed, follow its **Add credit
   card** link (or **Settings > Subscription > Payment method**) and add
   the card. Don't change the plan: stay on **Free**, and turn on no paid
   add-on.
3. Don't add the domain by hand: the `infra` apply does that, so the
   setting stays in code. Close the page.
4. Tell the thread "card added". An agent then re-runs or asks you to
   approve the `infra-credentials` apply of the auth0 stack.

## Where secrets go

None. The card stays with Auth0; nothing goes into git, a GitHub secret
or OpenTofu state.

## Verify

- **Settings > Subscription** still shows the **Free** plan, with the card
  as payment method and no invoice.
- After the apply, **Branding > Custom Domains** lists
  `account.jimhillr.com` as pending verification, then ready: Auth0
  checks the DNS-only CNAME `account` in [the zone code](../../../infra/src/stacks/zones.rs) on its
  own (about an hour on 2026-12-15).
- <https://account.jimhillr.com/.well-known/openid-configuration> answers
  with `"issuer":"https://account.jimhillr.com/"`.
- The quarterly `auth0-billing` settings check in
  [standards/settings.toml](../../settings.toml) keeps confirming the plan
  and that nothing was billed.

## Undo or rotate

Remove the card in **Settings > Subscription > Payment method**. First
move products back to the tenant's own domain, or sign-in on
`account.jimhillr.com` stops working. Then remove the custom domain from
the auth0 stack, and its apply deletes it (a `needs-human` PR that says
in Attention whether anything still signs in there, infra decision 0003).
Set [cost/budgets/auth0.toml](../../../cost/budgets/auth0.toml) back to
`mode = "free"` in the same PR.
