# sponsor: audit of the Stripe keys

Jim, 2026-12-09: "ensure the banking secrets are properly safe and secret
and there are no known threat vectors." This audit, done on 2026-12-12,
checks every Stripe key the portal and its neighbors use against
[secrets/AGENTS.md](../../secrets/AGENTS.md), the
[keys runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md)
and [secret-rotation.md](../../standards/docs/secret-rotation.md). It backs
risk R7 in [threat.md](threat.md) and gate G8 in
[live-readiness.md](live-readiness.md). No key value was read or written
to do it.

## Verdict

The portal key is made, held, scoped and rotated as the rules say, and
this audit's PR closes the two gaps found in the key itself: a key bound as
Text now fails the deploy, and a standard (`sk_`) key is refused by the
Worker. One gap was outside the key: the Cloudflare deploy token
was a repository secret, so a workflow run on any branch could deploy code
that reads the key. It is closed since 2026-12-13: the token is only in the
main-only `production` environment
([runbook](../../standards/docs/runbooks/move-deploy-token-to-production.md)). Jim confirmed on
2026-12-12 that he is the Stripe account's only team member and that
two-step sign-in is on with an authenticator app (TOTP); the rest of the
`stripe-account-settings` check in
[settings.toml](../../standards/settings.toml) stays due.

## The keys

| | `STRIPE_PORTAL_KEY` | `STRIPE_LEDGER_READ_KEY` | `STRIPE_INFRA_READ_KEY`, `STRIPE_INFRA_APPLY_KEY` |
| --- | --- | --- | --- |
| State | Test key in use since 2026-12-08; live key waits for Jim's sign-off | Not made | Not made |
| Made by | Jim in the Stripe dashboard (Stripe has no API that makes keys), [runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md#the-portal-key-now) | Jim, same runbook, when the money run needs it | Jim, same runbook, when the `stripe` stack exists |
| Kind | Restricted key, `rk_test_` now, `rk_live_` later | Restricted | Restricted |
| Scope | Checkout Sessions: Write, nothing else | Charges, Balance, Disputes, Invoices: Read | Products, Prices: Read; and Write |
| Stored | Only as the Worker secret on `jimhillr-sponsor`, type `secret_text` (checked 2026-12-12 through the Cloudflare API, name and type only) | Only where the money run reads it, named when made | Only where the stack reads it, named when made |
| Never in | git, OpenTofu state, GitHub secrets, a password manager, a chat or a note ("A key lives only in its target secret") | Same | Same |
| Used by | `POST /go`: one `POST /v1/checkout/sessions` per sponsor, over HTTPS to `api.stripe.com` | The daily money run | `infra` plans and applies |
| Rotated | Roll key in Stripe, then edit the Worker secret: yearly (`rotate-stripe-keys` check) and at once on a suspected leak | Same | Same |

None of the keys can refund, pay out or change the account: those stay
Jim's own clicks.

## Who and what can reach the portal key

| Path | Can it read the value? | Control |
| --- | --- | --- |
| Cloudflare dashboard and API | No: a Secret is write-only once saved | Type Secret, enforced by `deploy:secret-types` on every deploy |
| Cloudflare account members | Can't read it, but a member can deploy code that sends it elsewhere | One member, Jim, as Super Administrator (checked 2026-12-12) |
| Cloudflare API tokens with Workers Scripts Write | Same as a member: can deploy code that leaks it | `jimhillr-deploy` only, minted and rotated by Infra Mint (`cloudflare-api-token-scopes` check). Only in the main-only `production` and `infra` environments since 2026-12-13: [runbook](../../standards/docs/runbooks/move-deploy-token-to-production.md) |
| Pull request CI | No | `pull-request-ci.yml` passes no Cloudflare secret to project jobs |
| Old Worker versions | Not for a Secret. The 2026-12-08 test key added as Text is still readable in version `ab43530a`; it was rolled the same day, so it opens nothing | `preview_urls = false`, so old versions answer no URL; a Text key fails the deploy from now on |
| Workers Logs and `wrangler tail` | No: the Worker never logs the key | `SecretKey` has no `Display` and a redacted `Debug`; `HttpRequest`'s `Debug` hides `Authorization`; the one error log names the app id and Stripe's message, which masks keys; invocation logs (request headers) are off |
| Stripe's request log | Shows each request a key made, never the key | Jim is the only one who can see it (team check below) |
| Stripe dashboard | Anyone signed in as the owner can make or roll keys | Two-step sign-in (TOTP) and a team of one, confirmed by Jim 2026-12-12; rechecked by `stripe-account-settings` (Personal details > Two-step authentication, and Settings > Team) |
| The browser | No: the key never leaves the Worker | Hosted Checkout; the page has no JavaScript and a CSP with `form-action` only to us and `checkout.stripe.com` |

## Threat vectors

| Vector | Control | Status |
| --- | --- | --- |
| A key pasted as Text instead of Secret | Runbook step 1 says Secret in bold, and why; `deploy:secret-types` fails any deploy where a binding named `*_KEY`, `*_TOKEN`, `*_SECRET`, `*_PASSWORD` or `*_PASSPHRASE` isn't a Secret, printing names and types only (checked on all 9 Workers on 2026-12-12: none) | Closed by this PR |
| A standard `sk_` key pasted instead of a restricted one (full account access, refunds, payouts) | The Worker uses only `rk_live_` and `rk_test_` keys and otherwise stays at "opens soon" and logs which secret to fix, never its value (`src/key.rs`) | Closed by this PR |
| Too wide a scope | Checkout Sessions: Write only; runbook step 4 asks Jim to check the list when he makes the live key. Stripe's Write level likely also reads past sessions, which hold a sponsor's name and email, so a leaked portal key exposes sponsors, not only our name | Accepted; it is why a leak means roll at once |
| Code on a branch deploys a Worker that exfiltrates the key | Push Main's `guard` refuses refs not on main, but a branch's own copy of the workflow can skip it while the deploy token was a repository secret | **Closed** 2026-12-13: [runbook](../../standards/docs/runbooks/move-deploy-token-to-production.md) |
| A compromised dependency reads the key at runtime | Lockfiles, Dependabot, license audit and review on each bump (R12); the key reaches only `api.stripe.com` | Accepted (Low) |
| A leaked key used from elsewhere | Stripe IP restrictions don't fit: Workers send from Cloudflare's changing addresses. Roll on suspicion; Stripe's request log shows every use | Accepted; the 502 alert in [watch-for-abuse.md](../issues/watch-for-abuse.md) also catches a revoked or rolled key |
| Someone else in the Stripe or Cloudflare account | One member each; Stripe two-step sign-in and team rechecked by the settings check | Met: Cloudflare checked by API, Stripe confirmed by Jim, 2026-12-12 |
| A key kept forever | Yearly roll (`rotate-stripe-keys`), test key deleted once live | Met by process |
| A rollback to a Worker version from before a key roll | Secrets belong to versions, so that version holds the old, rolled key and every checkout fails with 502 until the secret is edited again | Added to [rehearse-rollback.md](../issues/rehearse-rollback.md) |

## Later

When secret management's Secrets Store is live, the portal key moves there
(`secrets_store_secret` passes `deploy:secret-types`). The ledger and
infra keys get their own rows above when they are made.
