# 0005. Keep Auth0's hosted login page, on our own domain, and don't build our own

- Status: Accepted (Jim chose "Keep Universal Login" in the project thread, 2026-12-12)
- Decided by: Jim
- Date: 2026-12-12
- Builds on: [decision 0004](0004-backup-sign-in-vendor.md) (Zitadel
  Cloud backup seat and the Auth0 exit path),
  [decision 0027](../../../standards/docs/decisions/0027-one-jimhillr-account.md)
  (one shared jimhillr account), and
  [user trust first](../../../standards/docs/user-trust.md)
- Closes: the backlog issue "own login page or Universal Login" (deleted
  by this PR)

## Context

Jim, 2026-12-09: "I think we should seriously consider not using
universal login, but let's backlog that tech decision for another time."
On 2026-12-12 he asked for it again, while another piece of work restyles
Universal Login to match the www site and moves it to
`account.jimhillr.com` (Jim chose the custom domain and page template on
2026-12-12 and is putting a card on file with Auth0;
[PR 1449](https://github.com/jimhillr/monorepo/pull/1449)).

Today every product signs in through Auth0's hosted page (Universal
Login) with the authorization code flow and PKCE: `auth_sdk`'s web flow
for browser apps and its RFC 8252 flow (system browser, loopback or
custom scheme) for desktop and mobile apps. Auth0 only says who someone
is; authorization lives in the repo and in each app's D1 tenant
(decisions [0001](0001-roles-in-the-repo-sealed-grants.md) to
[0003](0003-cedar-spike.md)). Cloudflare Access uses Auth0 as its OIDC
login in front of the management apps.

The question is where people type their password (or use their passkey),
who builds and runs that page, and what each answer does to user trust,
cost and a move to the backup vendor.

## Options

Facts below were read on 2026-12-12 from Auth0's and Zitadel's docs and
from secondary pricing pages; figures marked "unverified" need a check
before anyone pays.

### A. Universal Login on `account.jimhillr.com`, themed in IaC (in progress)

Auth0 hosts the page; we set its theme, logo, text and (if the plan
allows it) a page template from `infra`. The address is ours, so a move
to Zitadel keeps it.

- **Security:** passwords are only ever typed on one page we don't run,
  so none of our Workers sees a password. Auth0 keeps bot detection,
  brute-force protection, breached-password checks, MFA and passkeys
  working and patched. Single sign-on across every jimhillr app works
  because there is one login origin. Passkeys are bound to
  `account.jimhillr.com`, which we own, so they survive a vendor move as
  long as the new vendor serves the same address.
- **Look:** the theme gets most of the www look. A full page template
  (the night-sky band, our layout) needs a custom domain, and free
  tenants report a 402 "paid subscription required" on the template
  endpoint even with one, so the full layout may need Essentials.
- **Vendor exit:** cheap. Our apps only know an OIDC issuer; the move is
  the migration plan in decision 0004, plus rebuilding the theme in
  Zitadel's hosted login (its branding settings, or its open source
  login app if we want our own layout there).

### B. Universal Login with our own screens (Advanced Customizations)

Auth0's Advanced Customizations for Universal Login (ACUL) lets us ship
our own front end for each login screen, which Auth0 serves on our custom
domain and drives with its SDK. We'd get the full www look and still keep
passwords off our servers.

- **Security:** the same as A: Auth0 still runs the page and the checks.
  We'd own more front-end code on the login path, so a bug in our screens
  (an injected script, a broken passkey prompt) is now ours.
- **Cost:** a paid plan. Auth0's forum says ACUL starts at B2C Essentials
  (unverified), $35 a month for 500 monthly active users and about
  $0.07 per active user above that.
- **Vendor exit:** worse than A. The screens are written to Auth0's
  screen model and SDK, so they don't move to Zitadel; we'd rewrite them
  against Zitadel's session API or fall back to its hosted page.

### C. Our own login page on our origin, calling Auth0's APIs (embedded login)

A page (a Worker on `account.jimhillr.com` or inside each app) takes the
password or passkey and calls Auth0 directly: the password grant from a
Worker, or Auth0.js cross-origin login from the browser, plus the MFA and
native passkeys APIs.

- **Security, the main reason not to:**
  - Our code handles every password. A bug, a log line or a compromised
    dependency in that Worker leaks credentials; with A or B nothing we
    run ever sees one. Our threat model and public surfaces grow by a
    credential-handling service.
  - Auth0 recommends Universal Login over embedded login, and its
    cross-origin mode relies on third-party cookies that browsers are
    removing; embedded login needs a custom domain on the same site to
    work at all.
  - The password grant skips parts of Auth0's attack protection unless we
    forward each user's IP correctly, and it can't do single sign-on, so
    every app would ask for the password again.
  - If the page lives inside each app, users learn to type their jimhillr
    password on many origins, which is what phishing relies on. Passkeys
    then need one shared relying party for every app.
  - MFA, passkeys, password reset, email verification, account lockout
    and sign-up are all ours to build, test and keep patched.
- **Cost:** Auth0 stays free (the native passkeys API needs the custom
  domain, which A already adds). The cost is effort: about 6 to 10 Claude
  Code sessions to build it, a security review, a threat model update, and
  ongoing upkeep in every one of them.
- **Vendor exit:** the page looks the same after a move, which is the
  one real gain. But every call behind it is rewritten for Zitadel's
  session and user APIs, so the move costs more, not less, than with A.

### Not an option here: being our own identity provider

Running our own OIDC issuer is the self-hosted seat in decision 0004,
picked separately
([self-hosted-sign-in-selection](../../issues/self-hosted-sign-in-selection.md)).

## Decision

1. **Keep Universal Login (option A).** Auth0 hosts the only page where
   anyone types a jimhillr password, on our own address,
   `account.jimhillr.com`, themed to match the www site from `infra`.
   That is the work already in progress; this decision adds nothing to
   it.
2. **Don't build our own login page (option C)** while Auth0 or Zitadel
   carries sign-in. Taking passwords onto our own servers adds a way to
   leak them and gains users nothing they'd notice except the look,
   which A mostly gives.
3. **Don't buy ACUL (option B) for looks alone.** Reconsider it only if
   Auth0 goes to a paid plan for another reason, and then weigh its exit
   cost against the full-layout page template.
4. **Turn passkeys on only on `account.jimhillr.com`,** never on the
   Auth0 tenant domain, so they survive a move (decision 0004 point 5).
5. **Revisit** when one of these happens: we move to Zitadel (its open
   source login app can run on our address, which makes our own layout
   cheap there); the self-hosted seat is picked; or Universal Login stops
   letting us meet a user-trust or accessibility rule we can't meet
   otherwise.

## Consequences

- No new work: the restyle and custom domain go ahead as already planned.
- `auth_sdk` keeps only the redirect flows (web and RFC 8252); no
  password or passkey code goes into it.
- The backlog issue for this question is deleted by this PR.

## Cost at scale

Active users are guesses: today 2 products sign people in, and only a
handful of accounts exist.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | ~37 projects, 2 with sign-in, under 100 monthly actives | A: $0 (custom domain on the free plan, card on file, not charged); B: about $35; C: $0 | Auth0 Free: 25,000 monthly actives, 1 custom domain | A: in progress; B: about 3 sessions; C: about 6 to 10 sessions plus a security review |
| 5x | ~5 products with sign-in, ~500 to 2,500 monthly actives | A: $0 (or about $35 to $175 if the full template needs Essentials); B: about $35 to $175; C: $0 | Same | A: a theme tweak per product; B and C: upkeep on every Auth0 change |
| 100x | ~100 products, ~25,000 monthly actives | A: $0 until Auth0 Free's 25,000 monthly actives run out; B: about $1,750 (unverified past 10,000); C: $0 to Auth0, but the most to run | Auth0's 25,000 monthly actives, hit at about the same point for all three | A: the same; B and C: a person-sized job to keep a login secure at that size |

## Downsides

- **The page isn't fully ours.** Without a paid template or ACUL the
  layout keeps Auth0's card shape; only colors, fonts, logo and text
  match www.
- **We trust Auth0 with every password.** That is already true today and
  stays true; decision 0004's exit path is the answer if that trust
  breaks.
- **Unverified prices.** ACUL's plan and Essentials' upper tiers come from
  forum posts and secondary pages.

## Sources

- [Auth0: Universal vs embedded login](https://auth0.com/docs/authenticate/login/universal-vs-embedded-login)
- [Auth0: Universal Login page templates](https://auth0.com/docs/customize/universal-login-pages/universal-login-page-templates)
  and [the free-tenant 402 report](https://community.auth0.com/t/custom-login-page-with-new-universal-login-a-paid-subscription-is-required-for-this-feature/151308)
- [Auth0: Advanced Customizations](https://auth0.com/docs/customize/login-pages/advanced-customizations)
  and [which plan has it](https://community.auth0.com/t/which-auth0-plan-is-required-for-advanced-customizations-for-universal-login-acul/204447)
- [Auth0: native passkeys API](https://auth0.com/docs/authenticate/database-connections/passkeys/native-passkeys-api)
- [Auth0 pricing changes](https://auth0.com/blog/upcoming-pricing-changes-for-the-customer-identity-cloud/)
- [Zitadel: hosted login](https://zitadel.com/docs/guides/integrate/login/hosted-login),
  [login app](https://zitadel.com/docs/guides/integrate/login-ui/login-app)
  and [passkeys](https://zitadel.com/docs/concepts/features/passkeys)
