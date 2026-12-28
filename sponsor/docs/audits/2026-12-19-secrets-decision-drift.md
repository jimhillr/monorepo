# Decision drift: sponsor's secrets

- Actor: secrets
- Audit: decision-drift
- Target: sponsor
- Date: 2026-12-19
- Charter: keep secrets out of git and state, every credential minted and rotated on schedule.

Asked for before the live Stripe key
([top-tier-gates-before-live-key.md](../../issues/top-tier-gates-before-live-key.md)):
check the portal's secrets against the four
[secrets decisions](../../../secrets/docs/decisions/). No key value was read.

## Since last look

The secrets actor's only earlier report is
[secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../../../secrets/docs/audits/2026-11-29-secrets-decision-drift.md),
on the broker; this is its first look at sponsor. Against the
[2026-12-12 key audit](../secrets-audit.md) things are better: the deploy
token is main-only since 2026-12-13, `deploy:secret-types` runs on every
Worker deploy, and the Worker refuses any key but a restricted `rk_` one.
What drifted is that two decisions accepted since then
([0003](../../../secrets/docs/decisions/0003-declared-secrets-named-by-kind.md)
on 2026-12-08 and
[0004](../../../secrets/docs/decisions/0004-mint-and-approve-in-pane.md)
and [iam 0002](../../../iam/docs/decisions/0002-deploy-token-per-project.md)
on 2026-12-12) set rules the live-key plan doesn't yet answer.

## Scope

- Secrets decisions 0001 to 0004, [secrets/AGENTS.md](../../../secrets/AGENTS.md),
  [stance.md](../../../secrets/docs/stance.md),
  [secret-rotation.md](../../../standards/docs/secret-rotation.md), the
  secrets issue files, iam decision 0002 and
  [infra/docs/secrets.toml](../../../infra/docs/secrets.toml).
- sponsor: `wrangler.toml`, `seats.toml`, `src/key.rs`,
  `src/worker_glue.rs`, `src/routes.rs`, `docs/secrets-audit.md`,
  `docs/live-readiness.md`, `docs/threat.md`, `docs/project.toml`, every
  issue file; `pay/core` and `pay/stripe` for `SecretKey`.
- The keys runbook
  [make-stripe-restricted-keys.md](../../../standards/docs/runbooks/make-stripe-restricted-keys.md),
  the `deploy:secret-types` task in `standards/tasks/`, and the Stripe
  entries in [settings.toml](../../../standards/settings.toml).
- Main at 004ac9d.

## Findings

### 1. `/readyz` says ready when the key is unusable (decision 0003 point 5)

Decision 0003 has a service treat a `jimhillr-unset-` placeholder as
missing and has `/readyz` name the unset secret. `worker_glue.rs` answers
every health route with `200 ok`, whatever the key's state. `key.rs`
would read a placeholder as "not a restricted key; roll and replace",
sending a person to roll a key that was never set, and logs that line on
every request. Payments still fail closed, so no sponsor is harmed; the
gap is that a broken live portal looks healthy.
Fixed 2026-12-28: `/readyz` answers `503 degraded` without a usable key, but
never names it or says why, so it gives an attacker no clue (Jim, 2026-12-28,
which overrides point 5 of decision 0003 here). The reason is only in the
Worker's logs, once per isolate, and a placeholder has its own log line
([key.rs](../../src/key.rs), [routes.rs](../../src/routes.rs)).

### 2. Every Worker deploy job can reach the portal key (iam decision 0002)

`cloudflare-deploy-sponsor` is declared but `active = false`, because
Cloudflare has no per-Worker token scope
([deploy-token-activate.md](../../../iam/issues/deploy-token-activate.md)).
So seven other Worker projects' deploy jobs hold the shared
`jimhillr-deploy` token, which can redeploy `jimhillr-sponsor` with code
that reads `STRIPE_PORTAL_KEY`. `secrets-audit.md` names that token as the
one path and marks it closed because it is main-only; G8 in
`live-readiness.md` and R7 in `threat.md` don't mention the shared reach.
Main-only and reviewed keeps it from being urgent, but the live key should
not go on without Jim choosing to accept it.
Issue: [deploy-token-reach-before-live-key.md](../../issues/deploy-token-reach-before-live-key.md).

### 3. The live key would be an unrecorded write (decision 0004 points 2 to 4)

Decision 0004 has every value a person writes approved in pane and
logged by the broker, and treats a write outside pane as leaked unless it
is a recorded break-glass write. Its phases are open
(`secrets/issues/mint-in-pane-1` to `-3`), and the live-key issue and
runbook still say paste it in the Cloudflare dashboard with no record.
Issue: [live-key-write-recorded.md](../../issues/live-key-write-recorded.md).

## Smaller notes

- Decision 0001 point 3 and 0003 point 1: sponsor has no
  `docs/secrets.toml` declaring `STRIPE_PORTAL_KEY`. Phase 1 of 0003
  already names sponsor first (below). Its rotation row and the
  `rotate-stripe-keys` settings check do exist.
- Decision 0003 point 2: `STRIPE_PORTAL_KEY` ends in `_KEY`, and the only
  plain var, `PORTAL_ORIGIN`, uses no reserved suffix. Met.
- Decision 0003 point 4: the 2026-12-08 test key stored as Text was
  rolled the same day; old version `ab43530a` still holds the dead value.
  Met.
- The runbook's portal step still says **Add** the secret, not edit an
  existing slot; that is 0003 phases 3 and 4.
- `key.rs` hands the key around as a plain `String` before `SecretKey`
  wraps it in `worker_glue.rs`. Nothing prints it today; wrapping it in
  `portal_key` would let the type keep it that way.
- [stance.md](../../../secrets/docs/stance.md) still dates from 2026-12-02
  and has no rule from decisions 0003 or 0004; 0003 phase 1 adds the
  naming rule, nothing yet adds 0004's.
- Decision 0001's plane rules hold: sponsor is shared plane, holds only its
  own runtime secret and never calls the broker.

## Already tracked

- Declaring sponsor's secrets and the static name check:
  [declared-secrets-1-manifest-and-names.md](../../../secrets/issues/declared-secrets-1-manifest-and-names.md).
- The daily live audit, the ensure step, the placeholder in shared code and
  edit-not-add runbooks: `secrets/issues/declared-secrets-2` to `-5`.
- Writes through pane, change log and inventory:
  `secrets/issues/mint-in-pane-1` to `-5`.
- Per-project deploy tokens:
  [deploy-token-activate.md](../../../iam/issues/deploy-token-activate.md).
- The Cloudflare connector's standing access, which could also write the
  Worker's secrets:
  [cloudflare-connector-standing-access.md](../../../secrets/issues/cloudflare-connector-standing-access.md).
- Abuse monitoring, the 502 alert on a rolled key:
  [watch-for-abuse.md](../../issues/watch-for-abuse.md).

## Not checked

- Live Cloudflare bindings and their types (no Cloudflare read from this
  sandbox); the 2026-12-12 audit checked them by API.
- Whether Stripe's Checkout Sessions **Write** level also reads past
  sessions (and so sponsors' names and emails). `secrets-audit.md` says
  "likely"; Stripe's [restricted keys docs](https://docs.stripe.com/keys/restricted-api-keys)
  don't say, and this sandbox can't reach Stripe to test it.
- Post-quantum TLS on the Worker's outbound call to `api.stripe.com`;
  that is the risk actor's lens, not this one.
