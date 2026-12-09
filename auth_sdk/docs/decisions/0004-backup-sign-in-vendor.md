# 0004. Zitadel Cloud is the backup sign-in vendor; Auth0 stays the only one on

- Status: Proposed (Jim's ask in the project thread, 2026-12-09; accepted when he approves its PR)
- Decided by: Jim
- Date: 2026-12-09
- Builds on: [reliability decision 0002](../../../reliability/docs/decisions/0002-two-saas-one-self-hosted.md)
  (two SaaS seats and one self-hosted seat), row 7 of the
  [vendor register](../../../reliability/docs/vendors.md#7-sign-in),
  [decision 0027](../../../standards/docs/decisions/0027-one-jimhillr-account.md)
  (one shared jimhillr account on Auth0), and the
  [Auth0 user export runbook](../runbooks/auth0-user-export.md) (how users
  come out and what they notice)

## Context

Jim, 2026-12-09: "Let's stick with Auth0 as a single vendor for now. We
probably should backlog a migration plan off of Auth0 if we ever needed
to. How are users exported? We should decide a second SaaS vendor as our
backup with a migration plan and then backlog a deeper tech selection for
self hosted."

Sign-in is class A (end users) and has one seat on: Auth0. Cloudflare
Access sits in front of the management apps with Auth0 as its OIDC login,
and authorization lives in the repo and each app's D1 tenant
([decision 0002](0002-one-admin-appoints-access-levels.md), Cedar spike
in decision 0003), so Auth0 only says who someone is. That makes the
port small: **an OIDC issuer** with discovery and a JWKS, which
`auth_sdk` and Cloudflare Access both already speak. A backup vendor has
to be a full OIDC provider for our own apps, not only an SSO broker.

What we need from it:

1. A standard OIDC provider (authorization code with PKCE, discovery,
   JWKS) for web, desktop and mobile apps, and for Cloudflare Access.
2. Import of Auth0's bcrypt password hashes, and ideally of Auth0's
   `user_id`, so `sub` doesn't change.
3. Passkeys and MFA.
4. A free plan for a seat that sits off, and a price we can live with if
   it ever carries everyone.
5. Low lock-in: open source, so the exit from it is as cheap as the exit
   to it.

## Options

Prices and limits are from vendor pages and search results read on
2026-12-09; the vendors' own pages couldn't be fetched from the agent
sandbox, so figures marked "unverified" need a check before sign-up.

| | Zitadel Cloud | Logto Cloud | WorkOS AuthKit | Clerk |
| --- | --- | --- | --- | --- |
| Free plan | 100 daily active users (a month's quota is the sum of daily actives) | 50,000 monthly active users (unverified) | 1,000,000 monthly active users | About 10,000 to 50,000 monthly users (unverified, changed in 2025) |
| Now (Auth0 on, this seat off) | $0 | $0 | $0 | $0 |
| 5x, if it carried everyone | $0 to $100 a month (Pro: 25,000 daily actives) | $0 | $0, plus $99 a month for our own sign-in domain | $0 to $25 a month (unverified) |
| 100x, if it carried everyone | About $100 to a few hundred a month | About $16 a month and up (Pro, unverified) | $99 a month (domain) | $25 a month plus per-user fees (unverified) |
| Password-hash import | Yes, bcrypt (the only one on by default in Cloud) | Yes, bcrypt, Argon2 and others | Yes, bcrypt, scrypt, PBKDF2, Argon2 and more | Yes, bcrypt and others |
| Keeps Auth0's `user_id` as `sub` | Yes, import takes a `userId` | No, Cloud refuses an `id` on import | No | No (keeps it as an external id) |
| OIDC provider for our own apps | Yes, its core product (OpenID certified) | Yes, built on an OIDC provider | Unclear: not confirmed for third-party OIDC clients | Limited ("Clerk as an identity provider") |
| Passkeys | Yes, as a first factor | Yes (unverified as a first factor) | Yes | Yes |
| Lock-in | Low: open source (AGPL-3.0), the same server self-hosts | Low: open source (MPL-2.0), self-hosts | High: closed | High: closed, SDK-centric |

Sources: [Zitadel pricing](https://zitadel.com/pricing),
[Zitadel daily active users](https://questions.zitadel.com/m/1461433149291499560),
[Zitadel user migration](https://zitadel.com/docs/guides/migrate/users),
[Logto pricing v2](https://blog.logto.io/logto-pricing-v2),
[Logto user migration](https://docs.logto.io/docs/recipes/migrations),
[WorkOS pricing](https://workos.com/pricing.md),
[WorkOS password migration](https://workos.com/docs/migrate/other-services.md),
[WorkOS passkeys](https://workos.com/changelog/passkeys).

## Decision

1. **Auth0 stays the only seat that is `on`.** Nothing changes for users.
2. **Zitadel Cloud is the second SaaS seat, `designed` and off.** It is the
   only candidate that is a certified OIDC provider, imports Auth0's
   bcrypt hashes *and* keeps Auth0's `user_id` as `sub`, so a move needs
   no remap of grants or D1 tables. Being open source, it is also a
   cheap exit from itself. It is a new vendor, so it is a candidate until
   Jim signs it off, which accepting this decision does.
3. **Logto Cloud is the runner-up,** if Zitadel's 100 daily actives become
   the deciding cost: cheaper at 100x, but every `sub` changes, so it
   needs the remap in the runbook.
4. **No user data in the backup while it is off.** Holding a copy of
   every account at a second vendor doubles where it can leak (user
   trust comes first). The seat holds only its configuration (from
   `infra`) and test accounts until a migration starts.
5. **Before we need it** (each is an issue file, none urgent):
   - put sign-in on our own name, `account.jimhillr.com`, before turning
     passkeys on, so a move keeps the same address
     ([own-sign-in-domain](../../issues/own-sign-in-domain.md));
   - build the export as a workflow
     ([auth0-export-workflow](../../issues/auth0-export-workflow.md));
   - stop depending on any vendor's `sub`
     ([own-user-id](../../issues/own-user-id.md));
   - pick the self-hosted seat
     ([self-hosted-sign-in-selection](../../issues/self-hosted-sign-in-selection.md)).

### Migration plan: Auth0 to Zitadel Cloud

Triggers: Auth0 is down past class A's 1-hour recovery target with no
end in sight, Auth0's free plan ends or changes in a way that costs us,
or Jim decides to leave. About 4 Claude Code sessions and 1 to 2 hours of
Jim's time, spread over about a week (plus Auth0's support wait if we
want password hashes).

1. **Sign-up and IaC** (Jim, then an agent). Jim makes the Zitadel Cloud
   organization (a human task with its runbook, written when this
   starts). An agent adds a `zitadel` stack in `infra` from the same
   definition of apps as the auth0 stack (one OIDC application per
   product and per native app, the branding, the password policy, MFA
   and passkeys on), using the Zitadel OpenTofu provider. Jim approves
   the apply (a credential change).
2. **Own domain.** Point `account.jimhillr.com` at Zitadel's custom domain
   (DNS in `infra`); until cutover, Auth0 keeps it.
3. **Trust both issuers.** `auth_sdk` changes from one issuer to a list
   (row 7's "Accept any") and checks `iss` with `sub`. Cloudflare Access
   gets Zitadel as a second login method. Deploy with only Auth0 in the
   list for products; test with Zitadel on preview builds and test
   accounts.
4. **Drill.** Run the [export runbook](../runbooks/auth0-user-export.md)
   on test accounts only, import into Zitadel, sign in to every product
   with them, and check `sub` is unchanged. Fix what fails; this is also
   the yearly drill once the seat is `designed`.
5. **Tell users** a week ahead: release notes, each product's user
   guide, and an email (sent only with Jim's go-ahead) saying what they
   will notice.
6. **Export and import for real.** Freeze sign-ups on Auth0 for the
   window (a few minutes), export profiles (and hashes if Jim chose the
   paid month), import into Zitadel with `userId` = Auth0's `user_id`.
7. **Cut over.** Switch each product's issuer to Zitadel and move
   `account.jimhillr.com` to it, one product at a time, smallest first.
   Each step is a normal PR through the gate and Push Main CI/CD.
8. **Verify** with the product evals and by signing in with a real
   account per product: `iss` is Zitadel and `sub` is unchanged.
9. **Leave Auth0.** After 30 days with no sign-ins, retire the Auth0
   stack and the tenant in `standards/resources.toml` (Jim approves),
   update row 7 of the register, and delete the export files.

If we ever move to Logto instead, add the remap step from the runbook
between 6 and 7.

## Consequences

- Row 7 of the vendor register names Zitadel Cloud as its second seat
  (`named` until this is accepted, `designed` after).
- No vendor account, cost or live change until a trigger fires.
- The four issue files above are the backlog for this domain.

## Cost at scale

Auth0 stays on its free plan (25,000 monthly active users) at every scale
below, so the backup costs nothing while it is off.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | ~37 projects, 2 with sign-in | $0 (seat off, no account) | Auth0 Free: 25,000 monthly actives; Zitadel Free: 100 daily actives if switched on | This PR; about 4 sessions if a trigger fires |
| 5x | ~5 products with sign-in | $0 off; $0 to $100 if Zitadel carried everyone | Zitadel's 100 daily actives (summed a month), so Pro at $100 once real traffic moves | Same; one more OIDC application per product in each stack |
| 100x | ~100 products | $0 off; about $100 to a few hundred if on; Logto would be cheaper here | Zitadel Pro's 25,000 daily actives; Auth0's 25,000 monthly actives would be hit first | Same per product; the migration itself is one plan regardless of size |

## Downsides

- **Zitadel's free plan is small.** 100 daily actives is fine for a seat
  that is off or for a drill, but a real move would likely need Pro
  ($100 a month) at 5x. Logto is the cheaper fallback, at the price of a
  `sub` remap.
- **Moving still costs users something.** Without a paid Auth0 month,
  every password user resets; every passkey and MFA user re-enrolls.
- **AGPL-3.0.** Fine for using the service and for running it ourselves
  unmodified; if we ever changed its code and offered it as a service,
  we'd have to publish the changes. The self-hosted selection weighs it.
- **Unverified figures.** Several prices above come from secondary
  sources; recheck them at sign-up.

## Follow-up

- [own-sign-in-domain](../../issues/own-sign-in-domain.md)
- [auth0-export-workflow](../../issues/auth0-export-workflow.md)
- [own-user-id](../../issues/own-user-id.md)
- [self-hosted-sign-in-selection](../../issues/self-hosted-sign-in-selection.md)
