# 0004. Mint, write and approve every secret through the broker and pane, not GitHub

- Status: Proposed (Jim accepts it by approving its PR)
- Date: 2026-12-12
- Deciders: Jim
- Asked by: Jim, 2026-12-12: "As a part of our long term goal of making
  GitHub only a forge, can we make a plan to migrate our infra minting and
  secrets management off of GitHub. I think I'd rather do approvals in pane
  with much clearer information about what I'm approving. We can track
  these changes in some change log as a part of our broker service I
  think?" Then: "every single secret that is ever written by any user need
  to go through an approval flow in broker/pane and we should be able to
  track it. That includes root credentials." And: "this new feature should
  include a full inventory of every secret that exists and when it was
  rotated and who approved it."
  Then, after the plan landed: "I think we should put together something
  in pane such that for each token or account we have regular reviews of
  the permissions and get approval from a human that the permissions are
  safe."
- Amended: 2026-12-12, point 7 (permission reviews). Jim accepts the
  amendment by approving its PR.
- Number: project-local, like [0001](0001-secrets-domain.md) to
  [0003](0003-declared-secrets-named-by-kind.md).
- Plan: [2026-12-mint-and-approvals-in-pane.md](../plans/2026-12-mint-and-approvals-in-pane.md)
- Changes, once its phases land: repo decisions
  [0010](../../../standards/docs/decisions/0010-credential-second-approval.md)
  (the second approval moves from the `infra-credentials` GitHub
  environment to a passkey record in pane) and
  [0011](../../../standards/docs/decisions/0011-mint-secrets-by-workflow.md)
  (the broker mints, not a GitHub workflow), and the "No secrets in git or
  state" rule in [secrets/AGENTS.md](../../AGENTS.md) ("stored only as
  GitHub or vendor secrets"). Each is edited by the phase PR that makes it
  true, not by this one.

## Context

Infra Mint (a GitHub Actions workflow running `infra/scripts/mint.sh`)
makes our infra tokens and stores them as GitHub secrets. Its runs and
Infra Apply's credential runs wait for Jim in the `infra-credentials`
GitHub environment. Hand-made values (bootstrap tokens, App keys, Stripe
keys) are pasted into GitHub or vendor dashboards with no record. GitHub is
to be only a forge (Jim, 2026-12-06).

On 2026-12-12 Jim ran several mint runs with secret names typed into a
`rotate` input after PRs that had already said what changed, and a read
scope a stack needed but its shared read token lacked broke plans for every
stack until a mint ran. The environment review he approved showed none of
what it would change.

## Options considered

| Option | Approvals | Record | Money now, 5x, 100x |
| --- | --- | --- | --- |
| A. Keep Infra Mint on GitHub, improve its inputs and summaries | GitHub environment review (no detail) | GitHub run logs, 90 days | $0, $0, $0 |
| B. Move the mint to GitLab CI or another forge's CI | That forge's protected environments | That forge's logs | $0; GitLab CI minutes are the tight budget |
| C. **Broker mints, pane approves with a passkey, broker keeps a change log and the inventory** | pane card computed by the broker, passkey-signed, bound to the request hash | Hash-chained, ML-DSA-signed log in the broker's Durable Object, copied daily to a repo data branch on both forges | $0, $0, $0 on Workers Free, Durable Objects SQLite and Secrets Store (beta) |
| D. A SaaS secrets manager (Bitwarden Secrets Manager, Infisical) with its own approvals | The vendor's UI, not ours, so it can't show plan diffs | The vendor's audit log | $0 on free plans with low caps; paid at 5x; not an approved vendor |

A only treats the symptoms and keeps GitHub as the secrets manager. B moves
the dependency to another forge. D adds a vendor that can't show what an
apply does. C is what the [secrets vision](../plans/2026-11-secrets-vision.md)
already points to.

## Decision

Adopt **C**, in the plan's phases, each one issue file under the epic
`secrets / Mint and approve in pane` in [issues/](../../issues/).

1. **Declarations drive minting.** What is minted, with which scopes and
   for which targets, is declared in `infra/docs/secrets.toml`; a merged
   change to it is the only way to change a minted credential, and makes
   one change request. PR CI checks that each stack's read credential
   covers what the stack reads.
2. **Every secret write is approved in pane and logged by the broker**:
   mints, rotations, scope changes, credential applies, and every value a
   person writes, root credentials included. A person writes a value on
   pane's Write a secret page, encrypted in the browser to the broker
   (ML-KEM-768), never in a dashboard. Approval is Jim's passkey tap on a
   card the broker computes: plain-words summary, scope diff, targets,
   level, expiry, plan changes by review domain, cost and end-user risk
   flags, and hashes. Agents can't approve, because they hold no passkey.
3. **The broker keeps a change log and the inventory.** An append-only,
   hash-chained log of every request, approval, write and refusal, with a
   value fingerprint and never a value, signed daily with ML-DSA-65; and a
   daily inventory of every secret that exists, when it was last written
   and rotated, and who approved it. Both are on pane and on the
   `secrets-log` data branch.
4. **Writes outside pane are detected, not trusted.** The daily live audit
   flags a value changed with no log entry as an unapproved write and
   treats it as leaked. Break-glass writes are recorded and approved after
   the fact.
5. **Roots move to Secrets Store, bound only to the broker; Infra Mint,
   `mint.sh` and the `infra-credentials` environment retire** (phase 4).
6. Jim's choices in plan section 16 take their recommended options unless
   he says otherwise on the PR: self-written values are still approved as
   a separate step; routine rotations with unchanged scopes batch into one
   card a week; phase 0 starts now. The amendment adds choices 4 and 5
   (review cadence, what a missed review does), also on their
   recommended options.
7. **Every token and account gets a regular permission review in pane**
   (plan [section 9.2](../plans/2026-12-mint-and-approvals-in-pane.md#92-permission-reviews-amendment-jim-2026-12-12),
   phase 6). On a cadence by credential level (`root` and `minting` 30
   days, `credential` 60, `write` 90, `read` 180), and at once on drift,
   a legacy permission group or long disuse, Jim confirms with a passkey
   that its permissions are still safe, from a card showing declared
   versus live scopes, last use, legacy groups and hand-edit drift. Every
   review and every missed one is in the change log, and the inventory
   shows when each was last reviewed and by whom. A missed review pages
   Jim and blocks widening the credential; only a credential the vendor
   reports unused is revoked, at a second miss. One daily broker Worker
   cron runs it, listed by `chores schedules`, and it builds on the
   settings checks in `standards/settings.toml` rather than replacing
   them.

## Consequences

- Jim approves in one place, with the information to judge it, from a
  phone, and a GitHub suspension doesn't stop rotations.
- The broker gains a change log and an inventory. Both are records of its
  own actions, which stays within "the broker only issues tokens".
- pane gains four pages (Approvals, Write a secret, Changes and
  Inventory), all behind Access.
- Permissions are re-approved on a schedule, not only when they change,
  so a vendor's legacy permission group or a dashboard edit is caught
  within a day and reviewed, and an unused credential doesn't linger.
- A change to the broker, to the approval summary code or to the
  declarations is a `minting` change needing Jim.
- New classical-crypto exceptions in the cryptography inventory: WebAuthn
  passkeys, until authenticators offer ML-DSA.

## Cost at scale

From the plan's [section 14](../plans/2026-12-mint-and-approvals-in-pane.md#14-cost-at-scale).

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 37 | $0 | Secrets Store about 20 roots of 100 | About 8 PRs over phases 0 to 4 |
| 5x | 185 | $0 | Secrets Store about 30 of 100; about 150 change requests a month | A `docs/secrets.toml` entry per new secret |
| 100x | 3,700 | $0, or a few dollars if Secrets Store prices per secret at GA | Jim's taps: about 3,000 requests a month, handled by weekly batching and policy-approved per-job tokens; log under 1 GB with 400-day retention | Same |

Permission reviews (plan [section 14.1](../plans/2026-12-mint-and-approvals-in-pane.md#141-permission-reviews-section-92)) add $0 at every scale. Jim reviews about 5 cards a month now and about 6 at 5x; at 100x, `read` rows that match their declaration pass by policy and each product's own reviewer takes its `write` rows. About 2 more PRs (phase 6).

## Downsides

- The broker becomes the only way to write a secret, so a broker outage
  stops rotations and hand writes until it's back or break-glass is used.
- pane becomes a credential surface and needs short Access sessions.
- Vendor dashboards can't be locked yet, so a hand write there is caught
  within a day, not prevented.
- Secrets Store is beta; its limits or pricing could change.
